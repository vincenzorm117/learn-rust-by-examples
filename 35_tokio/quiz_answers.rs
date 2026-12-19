// Worked answers for quiz 35: tokio
//
// There is often more than one good answer. If the tests pass, yours is fine.

use std::future::Future;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::sync::{mpsc, oneshot};
use tokio::time::sleep;

// 1. Sleep for each number of milliseconds, all at the same time, and
// answer with the numbers in their original order. (Lessons 277 and 278)
async fn wait_all(delays: Vec<u64>) -> Vec<u64> {
    let tasks: Vec<_> = delays
        .into_iter()
        .map(|ms| tokio::spawn(async move {
            sleep(Duration::from_millis(ms)).await;
            ms
        }))
        .collect();
    let mut results = Vec::new();
    for task in tasks {
        results.push(task.await.unwrap());
    }
    results
}

// 2. Start two waits, of `a` and `b` milliseconds, and answer "a" or "b",
// whichever ends first. (Lesson 279)
async fn race(a: u64, b: u64) -> &'static str {
    tokio::select! {
        _ = sleep(Duration::from_millis(a)) => "a",
        _ = sleep(Duration::from_millis(b)) => "b",
    }
}

// 3. Run the future, but give up after `limit_ms` milliseconds, answering
// None. (Lesson 279)
async fn within<T>(limit_ms: u64, future: impl Future<Output = T>) -> Option<T> {
    tokio::time::timeout(Duration::from_millis(limit_ms), future).await.ok()
}

// 4. Add up the numbers in `tasks` spawned tasks, each adding a part of the
// list, and answer the total. (Lesson 278)
async fn parallel_sum(numbers: Vec<u64>, tasks: usize) -> u64 {
    if numbers.is_empty() {
        return 0;
    }
    let size = numbers.len().div_ceil(tasks);
    let handles: Vec<_> = numbers
        .chunks(size)
        .map(|part| {
            let part = part.to_vec(); // a task needs data it owns
            tokio::spawn(async move { part.iter().sum::<u64>() })
        })
        .collect();
    let mut total = 0;
    for handle in handles {
        total += handle.await.unwrap();
    }
    total
}

// 5. Start `producers` tasks that each send `each` messages into one mpsc
// channel, and answer how many messages the receiver got. (Lesson 280)
async fn count_messages(producers: usize, each: usize) -> usize {
    let (sender, mut receiver) = mpsc::channel(16);
    for _ in 0..producers {
        let sender = sender.clone();
        tokio::spawn(async move {
            for n in 0..each {
                sender.send(n).await.unwrap();
            }
        });
    }
    drop(sender); // otherwise recv waits forever
    let mut count = 0;
    while receiver.recv().await.is_some() {
        count += 1;
    }
    count
}

// 6. A counter actor (lesson 280): `start` spawns a task that owns the
// count, and the methods send it commands. Design the Command enum
// yourself. (Lesson 280)
enum Command {
    Add(i64),
    Get(oneshot::Sender<i64>),
}

#[derive(Clone)]
struct Counter {
    commands: mpsc::Sender<Command>,
}

impl Counter {
    fn start() -> Counter {
        let (commands, mut inbox) = mpsc::channel(32);
        tokio::spawn(async move {
            let mut count = 0;
            while let Some(command) = inbox.recv().await {
                match command {
                    Command::Add(amount) => count += amount,
                    Command::Get(reply) => {
                        let _ = reply.send(count);
                    }
                }
            }
        });
        Counter { commands }
    }

    async fn add(&self, amount: i64) {
        self.commands.send(Command::Add(amount)).await.unwrap();
    }

    async fn get(&self) -> i64 {
        let (reply, answer) = oneshot::channel();
        self.commands.send(Command::Get(reply)).await.unwrap();
        answer.await.unwrap()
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
    let mut wait = Duration::from_millis(10);
    let mut tries_left = tries;
    loop {
        let result = attempt().await;
        tries_left -= 1;
        if result.is_ok() || tries_left == 0 {
            return result;
        }
        sleep(wait).await;
        wait *= 2;
    }
}

// 8. Serve `connections` clients at the same time, each in its own task:
// answer every line with the line reversed, until the client stops sending.
// Return once they are all finished. (Lesson 281)
async fn serve_reversed(listener: TcpListener, connections: usize) -> std::io::Result<()> {
    let mut clients = tokio::task::JoinSet::new();
    for _ in 0..connections {
        let (stream, _) = listener.accept().await?;
        clients.spawn(async move {
            let (reader, mut writer) = stream.into_split();
            let mut lines = BufReader::new(reader).lines();
            while let Some(line) = lines.next_line().await? {
                let reversed: String = line.chars().rev().collect();
                writer.write_all(format!("{reversed}\n").as_bytes()).await?;
            }
            Ok::<(), std::io::Error>(())
        });
    }
    while let Some(result) = clients.join_next().await {
        result.unwrap()?;
    }
    Ok(())
}
