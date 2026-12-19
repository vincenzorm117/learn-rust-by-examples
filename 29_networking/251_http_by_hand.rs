// 251: HTTP by hand
//
// HTTP, the protocol of the web, is text over TCP. The client sends a request
// line ("GET /path HTTP/1.1"), header lines, and an empty line. The server
// answers with a status line ("HTTP/1.1 200 OK"), headers, an empty line, and
// the body. Real programs use a crate for this (section 35 uses tokio, a base
// for HTTP crates such as hyper and axum), but a tiny server and client fit
// in one page.
//
// Run: ./run 251
// While it waits at the end, try it in a browser, or with curl.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

fn serve(stream: TcpStream) -> io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    // Skip the headers: they end with an empty line.
    for line in reader.lines() {
        if line?.is_empty() {
            break;
        }
    }

    let path = request_line.split_whitespace().nth(1).unwrap_or("/");
    let (status, body) = match path {
        "/" => ("200 OK", "<h1>Hello from Rust</h1>\n".to_string()),
        "/time" => ("200 OK", format!("{:?}\n", std::time::SystemTime::now())),
        _ => ("404 Not Found", format!("nothing at {path}\n")),
    };
    let mut stream = stream;
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn get(address: std::net::SocketAddr, path: &str) -> io::Result<String> {
    let mut stream = TcpStream::connect(address)?;
    // HTTP lines end with \r\n.
    write!(stream, "GET {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n")?;
    let mut response = String::new();
    stream.read_to_string(&mut response)?; // the server closes when done
    Ok(response)
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            thread::spawn(move || serve(stream));
        }
    });

    print!("{}", get(address, "/")?);
    println!("---");
    let response = get(address, "/missing")?;
    let status_line = response.lines().next().unwrap();
    let body = response.split("\r\n\r\n").nth(1).unwrap();
    println!("{status_line} / {body}");

    println!("---\nopen http://{address}/ in a browser in the next 5 seconds");
    thread::sleep(Duration::from_secs(5));
    Ok(())
}

// TRY IT: add a /hello/NAME path that greets NAME, and a request counter
// shared between the threads (lesson 192).
