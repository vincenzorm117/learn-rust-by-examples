// 248: TCP: a connection between two programs
//
// TCP gives two programs a reliable two-way stream of bytes. A server makes a
// TcpListener, bound to an address, and accepts connections; a client
// connects with TcpStream::connect. A TcpStream implements Read and Write
// (lesson 237), so everything from section 27 works on it.
//
// Binding to port 0 lets the system choose a free port, and local_addr says
// which. Here the server runs in a thread of the same program.
//
// Run: ./run 248

use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::thread;

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;
    println!("listening on {address}");

    // The server: accept one connection, and send back what arrives, until
    // the client closes its side.
    let server = thread::spawn(move || -> io::Result<u64> {
        let (mut stream, client) = listener.accept()?;
        println!("server: connection from {client}");
        let mut reader = stream.try_clone()?; // a second handle on the same connection
        io::copy(&mut reader, &mut stream)
    });

    // The client.
    let mut stream = TcpStream::connect(address)?;
    stream.write_all(b"hello over TCP")?;
    // "I am done sending": the server's read then sees the end, and stops.
    stream.shutdown(Shutdown::Write)?;

    let mut answer = String::new();
    stream.read_to_string(&mut answer)?;
    println!("client got back {answer:?}");

    println!("server echoed {} bytes", server.join().unwrap()?);

    // Nobody listening: the connection is refused.
    let closed = TcpListener::bind("127.0.0.1:0")?.local_addr()?; // dropped at once
    println!("{:?}", TcpStream::connect(closed).map_err(|error| error.kind()));
    Ok(())
}

// TRY IT: run `nc -l 9000` in another terminal, then change the client to
// connect to 127.0.0.1:9000, and type an answer in nc.
