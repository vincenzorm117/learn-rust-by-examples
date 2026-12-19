// 281: An async TCP server
//
// tokio::net has TcpListener and TcpStream with the same ideas as std's
// (lesson 248), but every operation is awaited. A server spawns a task per
// connection instead of a thread, so it can serve thousands of clients on a
// handful of threads. AsyncReadExt, AsyncWriteExt and AsyncBufReadExt give
// read, write_all and lines, like their std counterparts.
//
// This is the foundation that HTTP servers such as axum are built on.
//
// Run: ./run 281

use std::time::Instant;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

async fn handle(stream: TcpStream) -> std::io::Result<()> {
    let (reader, mut writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();
    while let Some(line) = lines.next_line().await? {
        writer.write_all(format!("{}\n", line.to_uppercase()).as_bytes()).await?;
    }
    Ok(())
}

async fn client(address: std::net::SocketAddr, id: usize) -> std::io::Result<String> {
    let stream = TcpStream::connect(address).await?;
    let (reader, mut writer) = stream.into_split();
    writer.write_all(format!("hello from client {id}\n").as_bytes()).await?;
    writer.shutdown().await?; // done sending
    let mut lines = BufReader::new(reader).lines();
    Ok(lines.next_line().await?.unwrap_or_default())
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    println!("listening on {address}");

    tokio::spawn(async move {
        loop {
            let Ok((stream, _)) = listener.accept().await else { break };
            tokio::spawn(handle(stream)); // one task per connection
        }
    });

    // A hundred clients at once. (Many more connecting in the same instant
    // can overflow the system's queue of connections waiting to be accepted.)
    let start = Instant::now();
    let mut clients = tokio::task::JoinSet::new();
    for id in 0..100 {
        clients.spawn(client(address, id));
    }
    let mut replies = Vec::new();
    while let Some(reply) = clients.join_next().await {
        replies.push(reply.unwrap()?);
    }
    replies.sort();
    println!("{} replies in {}ms, such as {:?}", replies.len(), start.elapsed().as_millis(), replies[0]);
    Ok(())
}

// TRY IT: make the server count connections with an AtomicUsize in an Arc,
// and answer each line with its connection number too.
