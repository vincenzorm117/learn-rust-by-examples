// Quiz 29: Networking (lessons 247-251)
//
// Replace each todo!() with your own code, then run: ./quiz 29
// Check just one challenge, such as number 3: ./quiz 29 3
// Worked answers: quiz_answers.rs, next to this file
//
// The tests talk to your code over 127.0.0.1, so no network is needed. A
// mistake can leave a test waiting for a message; if one seems to hang,
// press Ctrl-C and check it alone.

#![allow(unused)]

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::thread::{self, JoinHandle};

// 1. Describe an IP address given as text: "loopback", "private", "public",
// or "invalid" if it is not an IPv4 or IPv6 address. IPv6 addresses are
// only ever "loopback" or "public" here. (Lesson 247)
fn classify(text: &str) -> &'static str {
    todo!()
}

// 2. Start an echo server on a free port of 127.0.0.1, in a thread. It
// accepts one connection, sends back everything it receives until the
// client stops sending, and then ends with the number of bytes echoed.
// Answer with its address and the thread's handle. (Lesson 248)
fn start_echo_server() -> io::Result<(SocketAddr, JoinHandle<io::Result<u64>>)> {
    todo!()
}

// 3. Connect to `address`, send `message`, say you are done sending, and
// answer with everything the server sends back. (Lesson 248)
fn send_and_receive(address: SocketAddr, message: &str) -> io::Result<String> {
    todo!()
}

// 4. The reply to one line of a small protocol: "ADD 2 3" answers "5",
// "REVERSE abc" answers "cba", and anything else answers "ERROR". Numbers
// that do not parse also answer "ERROR". (Lesson 249)
fn reply(line: &str) -> String {
    todo!()
}

// 5. Serve `clients` connections from the listener, each in its own thread,
// answering each line with reply(line) on a line of its own, until the
// client closes the connection. Return once all of them are finished.
// (Lesson 249)
fn serve(listener: TcpListener, clients: usize) -> io::Result<()> {
    todo!()
}

// 6. Answer `count` UDP messages that arrive on the socket, each with the
// same bytes in reverse order, sent back to whoever sent it. (Lesson 250)
fn reverse_server(socket: UdpSocket, count: usize) -> io::Result<()> {
    todo!()
}

// 7. Read the first line of an HTTP request, such as "GET /index.html
// HTTP/1.1", and answer the method and the path. Answer None if it does not
// have exactly three parts, or the last one does not start with "HTTP/".
// (Lesson 251)
fn request_line(line: &str) -> Option<(String, String)> {
    todo!()
}

// 8. Send an HTTP GET request for `path`, and answer the status code and the
// body of the response. The server closes the connection after answering.
// (Lesson 251)
fn http_get(address: SocketAddr, path: &str) -> io::Result<(u16, String)> {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

use std::time::Duration;

#[test]
fn c01_classify() {
    assert_eq!(classify("127.0.0.1"), "loopback");
    assert_eq!(classify("::1"), "loopback");
    assert_eq!(classify("192.168.0.10"), "private");
    assert_eq!(classify("10.1.2.3"), "private");
    assert_eq!(classify("172.20.0.1"), "private");
    assert_eq!(classify("1.1.1.1"), "public");
    assert_eq!(classify("2001:db8::1"), "public");
    assert_eq!(classify("localhost"), "invalid");
    assert_eq!(classify("256.0.0.1"), "invalid");
}

#[test]
fn c02_echo_server() {
    // This also uses send_and_receive, from challenge 3.
    let (address, server) = start_echo_server().unwrap();
    assert!(address.ip().is_loopback());
    assert_ne!(address.port(), 0);
    assert_eq!(send_and_receive(address, "ping pong").unwrap(), "ping pong");
    assert_eq!(server.join().unwrap().unwrap(), 9);
}

#[test]
fn c03_send_and_receive() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut text = String::new();
        stream.read_to_string(&mut text).unwrap(); // waits for the client's shutdown
        stream.write_all(text.to_uppercase().as_bytes()).unwrap();
    });
    assert_eq!(send_and_receive(address, "loud").unwrap(), "LOUD");
    server.join().unwrap();
}

#[test]
fn c04_reply() {
    assert_eq!(reply("ADD 2 3"), "5");
    assert_eq!(reply("ADD -10 4"), "-6");
    assert_eq!(reply("ADD 1 x"), "ERROR");
    assert_eq!(reply("REVERSE abc"), "cba");
    assert_eq!(reply("REVERSE two words"), "sdrow owt");
    assert_eq!(reply("HELLO"), "ERROR");
    assert_eq!(reply(""), "ERROR");
}

#[test]
fn c05_serve() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || serve(listener, 2));

    let talk = |lines: &[&str]| -> Vec<String> {
        let stream = TcpStream::connect(address).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut replies = BufReader::new(stream.try_clone().unwrap()).lines();
        let mut stream = stream;
        lines
            .iter()
            .map(|line| {
                writeln!(stream, "{line}").unwrap();
                replies.next().unwrap().unwrap()
            })
            .collect()
    };
    // Two clients at the same time: the first stays connected while the
    // second talks, which only works if each has its own thread.
    let first = TcpStream::connect(address).unwrap();
    assert_eq!(talk(&["ADD 1 1", "REVERSE hi"]), ["2", "ih"]);
    drop(first);
    server.join().unwrap().unwrap();
}

#[test]
fn c06_reverse_server() {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let address = socket.local_addr().unwrap();
    let server = thread::spawn(move || reverse_server(socket, 2));

    let client = UdpSocket::bind("127.0.0.1:0").unwrap();
    client.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let mut buffer = [0; 100];
    for (message, expected) in [("abc", "cba"), ("stressed", "desserts")] {
        client.send_to(message.as_bytes(), address).unwrap();
        let (size, from) = client.recv_from(&mut buffer).unwrap();
        assert_eq!(from, address);
        assert_eq!(&buffer[..size], expected.as_bytes());
    }
    server.join().unwrap().unwrap();
}

#[test]
fn c07_request_line() {
    assert_eq!(request_line("GET /index.html HTTP/1.1"), Some(("GET".to_string(), "/index.html".to_string())));
    assert_eq!(request_line("POST /api HTTP/1.0"), Some(("POST".to_string(), "/api".to_string())));
    assert_eq!(request_line("GET /"), None);
    assert_eq!(request_line("GET / FTP/1"), None);
    assert_eq!(request_line("GET / HTTP/1.1 extra"), None);
}

#[test]
fn c08_http_get() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        for _ in 0..2 {
            let (stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut first = String::new();
            reader.read_line(&mut first).unwrap();
            let mut host = false;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                host |= line.to_lowercase().starts_with("host:");
                if line == "\r\n" || line.is_empty() {
                    break;
                }
            }
            let (status, body) = if first.starts_with("GET /hello HTTP/1.1") && host {
                ("200 OK", "hi there\nsecond line")
            } else {
                ("404 Not Found", "no")
            };
            let mut stream = stream;
            write!(stream, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
        }
    });
    assert_eq!(http_get(address, "/hello").unwrap(), (200, "hi there\nsecond line".to_string()));
    assert_eq!(http_get(address, "/other").unwrap(), (404, "no".to_string()));
    server.join().unwrap();
}
