// 229: Sleeping and waiting with a time limit
//
// thread::sleep pauses the current thread for at least the given Duration.
// Many waiting operations also come in a version with a time limit, such as
// recv_timeout on a channel (lesson 188), so a program cannot hang forever.
//
// Run: ./run 229

use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    let start = Instant::now();
    thread::sleep(Duration::from_millis(100));
    // At least 100ms; usually a little more.
    println!("slept {:?}", start.elapsed());

    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        for delay in [10, 30, 300] {
            thread::sleep(Duration::from_millis(delay));
            sender.send(delay).unwrap();
        }
    });

    // Wait at most 100ms for each message.
    loop {
        match receiver.recv_timeout(Duration::from_millis(100)) {
            Ok(delay) => println!("got the message sent after {delay}ms"),
            Err(RecvTimeoutError::Timeout) => {
                println!("nothing for 100ms; giving up");
                break;
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    // Doing something every 50ms, for a quarter of a second. Sleeping until
    // the next tick, rather than for 50ms, keeps small delays from adding up.
    let start = Instant::now();
    let mut next = start;
    for tick in 1..=5 {
        next += Duration::from_millis(50);
        thread::sleep(next.saturating_duration_since(Instant::now()));
        println!("tick {tick} at {}ms", start.elapsed().as_millis());
    }
}

// TRY IT: write a function `retry` that calls a closure up to 5 times,
// sleeping 10ms, then 20ms, then 40ms... between tries, until it returns true.
