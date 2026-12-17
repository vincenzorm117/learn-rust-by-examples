// 249: A server for many clients, speaking in lines
//
// TCP carries bytes, not messages, so the programs must agree on where one
// message ends: a protocol. One of the simplest is one message per line.
// A BufReader around the stream reads lines (lesson 239).
//
// To serve several clients at once, the server starts a thread for each
// connection it accepts. incoming() is an endless iterator of connections.
//
// Run: ./run 249

use std::io::{self, BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

// The protocol: ADD numbers..., UPPER text, or QUIT.
fn answer(line: &str) -> Option<String> {
    let (command, rest) = line.split_once(' ').unwrap_or((line, ""));
    Some(match command {
        "ADD" => match rest.split_whitespace().map(str::parse::<i64>).sum::<Result<i64, _>>() {
            Ok(sum) => sum.to_string(),
            Err(_) => "ERROR not a number".to_string(),
        },
        "UPPER" => rest.to_uppercase(),
        "QUIT" => return None,
        _ => format!("ERROR unknown command {command}"),
    })
}

fn handle(stream: TcpStream) -> io::Result<()> {
    let mut writer = stream.try_clone()?;
    for line in BufReader::new(stream).lines() {
        match answer(&line?) {
            Some(reply) => writeln!(writer, "{reply}")?,
            None => break, // dropping the stream closes the connection
        }
    }
    Ok(())
}

// A client that sends some lines and prints the replies.
fn client(name: &str, address: std::net::SocketAddr, lines: &[&str]) -> io::Result<()> {
    let stream = TcpStream::connect(address)?;
    let mut replies = BufReader::new(stream.try_clone()?).lines();
    let mut stream = stream;
    for line in lines {
        writeln!(stream, "{line}")?;
        println!("{name}: {line:<16} -> {}", replies.next().unwrap()?);
    }
    writeln!(stream, "QUIT")?;
    Ok(())
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;

    // The server runs in the background for as long as the program does.
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            thread::spawn(move || handle(stream));
        }
    });

    thread::scope(|s| {
        s.spawn(|| client("ana", address, &["ADD 1 2 3", "UPPER quiet"]));
        s.spawn(|| client("bo ", address, &["ADD 40 x", "HELLO", "ADD 40 2"]));
    });
    Ok(())
}

// TRY IT: run a server like this one on a fixed port, and talk to it from
// another terminal with `nc 127.0.0.1 PORT`.
