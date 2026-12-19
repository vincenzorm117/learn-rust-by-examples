// 246: Bounded channels and a pool of workers
//
// mpsc::channel (lesson 188) has no limit: a fast sender can fill memory
// while a slow receiver falls behind. mpsc::sync_channel(n) holds at most n
// messages, and send waits while it is full. That "back pressure" keeps a
// fast part of a program from running away from a slow one.
//
// A Receiver cannot be shared, but wrapped in a Mutex it can: several worker
// threads then take jobs from one channel. That is a thread pool, which
// saves starting a thread per job.
//
// Run: ./run 246

use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    // Room for 2 messages: the sender soon has to wait for the receiver.
    let (sender, receiver) = mpsc::sync_channel(2);
    let start = Instant::now();
    let producer = thread::spawn(move || {
        for n in 1..=5 {
            sender.send(n).unwrap();
            println!("{:>4}ms sent {n}", start.elapsed().as_millis());
        }
    });
    for n in receiver {
        thread::sleep(Duration::from_millis(50)); // a slow receiver
        println!("{:>4}ms received {n}", start.elapsed().as_millis());
    }
    producer.join().unwrap();

    // try_send does not wait: it fails if the channel is full.
    let (sender, _receiver) = mpsc::sync_channel(1);
    println!("{:?} {:?}", sender.try_send(1), sender.try_send(2));

    // A pool of 3 workers sharing one queue of jobs.
    let (jobs, queue) = mpsc::channel::<u64>();
    let queue = Arc::new(Mutex::new(queue));
    let (results, collected) = mpsc::channel();
    let workers: Vec<_> = (0..3)
        .map(|id| {
            let queue = Arc::clone(&queue);
            let results = results.clone();
            thread::spawn(move || {
                loop {
                    // The lock is held only while taking a job: the guard is
                    // dropped at the end of this statement.
                    let job = queue.lock().unwrap().recv();
                    let Ok(n) = job else { break }; // channel closed: stop
                    thread::sleep(Duration::from_millis(10 * n));
                    results.send((n, n * n, id)).unwrap();
                }
            })
        })
        .collect();
    drop(results);

    for n in 1..=6 {
        jobs.send(n).unwrap();
    }
    drop(jobs); // no more jobs: the workers' recv fails and they stop

    let mut done: Vec<(u64, u64, usize)> = collected.iter().collect();
    done.sort();
    for (n, square, id) in done {
        println!("{n}² = {square} (worker {id})");
    }
    for worker in workers {
        worker.join().unwrap();
    }
}

// TRY IT: make the pool a struct with `new(workers)`, `execute(job)` taking
// a Box<dyn FnOnce() + Send>, and a Drop that waits for the workers.
