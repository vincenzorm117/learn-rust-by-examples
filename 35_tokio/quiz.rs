// Quiz 35: tokio (lessons 277-281)
//
// Replace each todo!() with your own code, then run: ./quiz 35
// Check just one challenge, such as number 3: ./quiz 35 3
// Worked answers: quiz_answers.rs, next to this file
//
// The tests use #[tokio::test], which runs an async test in a runtime of its
// own. Some measure time, so on a very busy computer, run them again if one
// misses by a few milliseconds.

#![allow(unused)]

use std::future::Future;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::sync::{mpsc, oneshot};
use tokio::time::sleep;

// 1. Sleep for each number of milliseconds, all at the same time, and
// answer with the numbers in their original order. (Lessons 277 and 278)
async fn wait_all(delays: Vec<u64>) -> Vec<u64> {
    todo!()
}

// 2. Start two waits, of `a` and `b` milliseconds, and answer "a" or "b",
// whichever ends first. (Lesson 279)
async fn race(a: u64, b: u64) -> &'static str {
    todo!()
}

// 3. Run the future, but give up after `limit_ms` milliseconds, answering
// None. (Lesson 279)
async fn within<T>(limit_ms: u64, future: impl Future<Output = T>) -> Option<T> {
    todo!()
}

// 4. Add up the numbers in `tasks` spawned tasks, each adding a part of the
// list, and answer the total. (Lesson 278)
async fn parallel_sum(numbers: Vec<u64>, tasks: usize) -> u64 {
    todo!()
}

// 5. Start `producers` tasks that each send `each` messages into one mpsc
// channel, and answer how many messages the receiver got. (Lesson 280)
async fn count_messages(producers: usize, each: usize) -> usize {
    todo!()
}

// 6. A counter actor (lesson 280): `start` spawns a task that owns the
// count, and the methods send it commands. Design the Command enum
// yourself. (Lesson 280)
enum Command {
    // your variants
}

#[derive(Clone)]
struct Counter {
    commands: mpsc::Sender<Command>,
}

impl Counter {
    fn start() -> Counter {
        todo!()
    }

    async fn add(&self, amount: i64) {
        todo!()
    }

    async fn get(&self) -> i64 {
        todo!()
    }
}

// 7. Call `attempt` until it answers Ok, at most `tries` times, sleeping
// 10ms, then 20ms, then 40ms and so on between tries. Answer the last
// result. (Lessons 277 and 279)
async fn retry<T, E, F, Fut>(tries: u32, mut attempt: F) -> Result<T, E>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, E>>,
{
    todo!()
}

// 8. Serve `connections` clients at the same time, each in its own task:
// answer every line with the line reversed, until the client stops sending.
// Return once they are all finished. (Lesson 281)
async fn serve_reversed(listener: TcpListener, connections: usize) -> std::io::Result<()> {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

use std::time::Instant;
use tokio::net::TcpStream;

#[tokio::test]
async fn c01_wait_all() {
    let start = Instant::now();
    assert_eq!(wait_all(vec![100, 20, 60]).await, [100, 20, 60]);
    let took = start.elapsed();
    assert!(took >= Duration::from_millis(100) && took < Duration::from_millis(170), "not at the same time: {took:?}");
    assert!(wait_all(Vec::new()).await.is_empty());
}

#[tokio::test]
async fn c02_race() {
    assert_eq!(race(10, 100).await, "a");
    assert_eq!(race(100, 10).await, "b");
    let start = Instant::now();
    race(20, 1000).await;
    assert!(start.elapsed() < Duration::from_millis(200), "the loser was not cancelled");
}

#[tokio::test]
async fn c03_within() {
    assert_eq!(within(100, async { 5 }).await, Some(5));
    assert_eq!(within(30, sleep(Duration::from_secs(5))).await, None);
    assert_eq!(within(100, async { sleep(Duration::from_millis(10)).await; "late but ok" }).await, Some("late but ok"));
}

#[tokio::test]
async fn c04_parallel_sum() {
    assert_eq!(parallel_sum((1..=1000).collect(), 4).await, 500_500);
    assert_eq!(parallel_sum((1..=10).collect(), 3).await, 55);
    assert_eq!(parallel_sum(vec![7], 5).await, 7);
    assert_eq!(parallel_sum(Vec::new(), 2).await, 0);
}

#[tokio::test]
async fn c05_count_messages() {
    assert_eq!(count_messages(10, 100).await, 1000);
    assert_eq!(count_messages(1, 0).await, 0);
}

#[tokio::test]
async fn c06_counter() {
    let counter = Counter::start();
    let mut tasks = Vec::new();
    for _ in 0..50 {
        let counter = counter.clone();
        tasks.push(tokio::spawn(async move { counter.add(2).await }));
    }
    for task in tasks {
        task.await.unwrap();
    }
    counter.add(-30).await;
    assert_eq!(counter.get().await, 70);
}

#[tokio::test]
async fn c07_retry() {
    let mut calls = 0;
    let start = Instant::now();
    let result: Result<&str, String> = retry(5, || {
        calls += 1;
        let now = calls;
        async move { if now < 3 { Err(format!("failure {now}")) } else { Ok("worked") } }
    })
    .await;
    assert_eq!(result, Ok("worked"));
    assert_eq!(calls, 3);
    assert!(start.elapsed() >= Duration::from_millis(30), "no waiting between tries");

    let mut calls = 0;
    let result: Result<(), u32> = retry(3, || {
        calls += 1;
        let now = calls;
        async move { Err(now) }
    })
    .await;
    assert_eq!(result, Err(3));
}

#[tokio::test]
async fn c08_serve_reversed() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(serve_reversed(listener, 2));

    // The first client stays connected while the second talks.
    let first = TcpStream::connect(address).await.unwrap();
    let second = TcpStream::connect(address).await.unwrap();
    let (reader, mut writer) = second.into_split();
    let mut lines = BufReader::new(reader).lines();
    for (line, expected) in [("hello", "olleh"), ("abc def", "fed cba")] {
        writer.write_all(format!("{line}\n").as_bytes()).await.unwrap();
        let reply = tokio::time::timeout(Duration::from_secs(2), lines.next_line()).await.expect("no reply");
        assert_eq!(reply.unwrap().as_deref(), Some(expected));
    }
    drop(writer);
    drop(first);
    tokio::time::timeout(Duration::from_secs(2), server).await.expect("the server did not finish").unwrap().unwrap();
}
