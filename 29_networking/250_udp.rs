// 250: UDP: single messages
//
// UDP sends separate messages (datagrams) instead of a stream. There is no
// connection to set up, and each message arrives whole, or not at all: UDP
// does not resend lost messages or keep them in order. It suits things where
// speed matters more than every last message, such as games, voice and DNS.
//
// Each UdpSocket is bound to an address, and send_to names the receiver of
// each message. recv_from waits for a message and says who sent it.
//
// Run: ./run 250

use std::io;
use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

fn main() -> io::Result<()> {
    let server = UdpSocket::bind("127.0.0.1:0")?;
    let server_address = server.local_addr()?;

    // The server answers every message with the same text, reversed.
    thread::spawn(move || -> io::Result<()> {
        let mut buffer = [0; 1500];
        loop {
            let (size, sender) = server.recv_from(&mut buffer)?;
            let reversed: Vec<u8> = buffer[..size].iter().rev().copied().collect();
            server.send_to(&reversed, sender)?;
        }
    });

    let client = UdpSocket::bind("127.0.0.1:0")?;
    // Do not wait forever for an answer that may never come.
    client.set_read_timeout(Some(Duration::from_secs(1)))?;

    let mut buffer = [0; 1500];
    for message in ["hello", "datagram", "racecar"] {
        client.send_to(message.as_bytes(), server_address)?;
        let (size, from) = client.recv_from(&mut buffer)?;
        println!("{message} -> {} (from port {})", String::from_utf8_lossy(&buffer[..size]), from.port());
    }

    // connect fixes the other side, so send and recv need no address.
    client.connect(server_address)?;
    client.send(b"connected")?;
    let size = client.recv(&mut buffer)?;
    println!("{}", String::from_utf8_lossy(&buffer[..size]));

    // A buffer that is too small cuts the message off.
    client.send(b"a long message")?;
    let mut small = [0; 4];
    let size = client.recv(&mut small)?;
    println!("{size} bytes: {}", String::from_utf8_lossy(&small));

    // Nobody answers on this port, so recv gives up after the timeout. The
    // error kind is WouldBlock on some systems, and TimedOut on others.
    let silent = UdpSocket::bind("127.0.0.1:0")?;
    client.connect(silent.local_addr()?)?;
    client.send(b"anyone?")?;
    println!("{:?}", client.recv(&mut buffer).map_err(|error| error.kind()));
    Ok(())
}

// TRY IT: send 1000 numbered messages as fast as you can, and count how many
// the server gets. On the loopback address it is usually all of them.
