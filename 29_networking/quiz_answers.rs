// Worked answers for quiz 29: Networking
//
// There is often more than one good answer. If the tests pass, yours is fine.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::thread::{self, JoinHandle};

// 1. Describe an IP address given as text: "loopback", "private", "public",
// or "invalid" if it is not an IPv4 or IPv6 address. IPv6 addresses are
// only ever "loopback" or "public" here. (Lesson 247)
fn classify(text: &str) -> &'static str {
    match text.parse::<IpAddr>() {
        Err(_) => "invalid",
        Ok(ip) if ip.is_loopback() => "loopback",
        Ok(IpAddr::V4(v4)) if v4.is_private() => "private",
        Ok(_) => "public",
    }
}

// 2. Start an echo server on a free port of 127.0.0.1, in a thread. It
// accepts one connection, sends back everything it receives until the
// client stops sending, and then ends with the number of bytes echoed.
// Answer with its address and the thread's handle. (Lesson 248)
fn start_echo_server() -> io::Result<(SocketAddr, JoinHandle<io::Result<u64>>)> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept()?;
        let mut reader = stream.try_clone()?;
        io::copy(&mut reader, &mut stream)
    });
    Ok((address, server))
}

// 3. Connect to `address`, send `message`, say you are done sending, and
// answer with everything the server sends back. (Lesson 248)
fn send_and_receive(address: SocketAddr, message: &str) -> io::Result<String> {
    let mut stream = TcpStream::connect(address)?;
    stream.write_all(message.as_bytes())?;
    stream.shutdown(Shutdown::Write)?;
    let mut answer = String::new();
    stream.read_to_string(&mut answer)?;
    Ok(answer)
}

// 4. The reply to one line of a small protocol: "ADD 2 3" answers "5",
// "REVERSE abc" answers "cba", and anything else answers "ERROR". Numbers
// that do not parse also answer "ERROR". (Lesson 249)
fn reply(line: &str) -> String {
    let error = || "ERROR".to_string();
    match line.split_once(' ') {
        Some(("ADD", numbers)) => numbers
            .split_whitespace()
            .map(str::parse::<i64>)
            .sum::<Result<i64, _>>()
            .map_or_else(|_| error(), |sum| sum.to_string()),
        Some(("REVERSE", text)) => text.chars().rev().collect(),
        _ => error(),
    }
}

// 5. Serve `clients` connections from the listener, each in its own thread,
// answering each line with reply(line) on a line of its own, until the
// client closes the connection. Return once all of them are finished.
// (Lesson 249)
fn serve(listener: TcpListener, clients: usize) -> io::Result<()> {
    let mut handles = Vec::new();
    for stream in listener.incoming().take(clients) {
        let stream = stream?;
        handles.push(thread::spawn(move || -> io::Result<()> {
            let mut writer = stream.try_clone()?;
            for line in BufReader::new(stream).lines() {
                writeln!(writer, "{}", reply(&line?))?;
            }
            Ok(())
        }));
    }
    for handle in handles {
        handle.join().unwrap()?;
    }
    Ok(())
}

// 6. Answer `count` UDP messages that arrive on the socket, each with the
// same bytes in reverse order, sent back to whoever sent it. (Lesson 250)
fn reverse_server(socket: UdpSocket, count: usize) -> io::Result<()> {
    let mut buffer = [0; 1500];
    for _ in 0..count {
        let (size, sender) = socket.recv_from(&mut buffer)?;
        buffer[..size].reverse();
        socket.send_to(&buffer[..size], sender)?;
    }
    Ok(())
}

// 7. Read the first line of an HTTP request, such as "GET /index.html
// HTTP/1.1", and answer the method and the path. Answer None if it does not
// have exactly three parts, or the last one does not start with "HTTP/".
// (Lesson 251)
fn request_line(line: &str) -> Option<(String, String)> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    match parts[..] {
        [method, path, version] if version.starts_with("HTTP/") => Some((method.to_string(), path.to_string())),
        _ => None,
    }
}

// 8. Send an HTTP GET request for `path`, and answer the status code and the
// body of the response. The server closes the connection after answering.
// (Lesson 251)
fn http_get(address: SocketAddr, path: &str) -> io::Result<(u16, String)> {
    let mut stream = TcpStream::connect(address)?;
    write!(stream, "GET {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n")?;
    let mut response = String::new();
    stream.read_to_string(&mut response)?;

    let bad = || io::Error::new(io::ErrorKind::InvalidData, "not an HTTP response");
    let (head, body) = response.split_once("\r\n\r\n").ok_or_else(bad)?;
    // "HTTP/1.1 200 OK": the code is the second word.
    let code = head.split_whitespace().nth(1).and_then(|code| code.parse().ok()).ok_or_else(bad)?;
    Ok((code, body.to_string()))
}
