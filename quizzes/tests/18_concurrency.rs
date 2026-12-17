// Quiz 18: Concurrency (lessons 184-193)
//
// Replace each todo!() with your own code, then run: ./quiz 18
// Check just one challenge, such as number 3: ./quiz 18 3
// Worked answers: quizzes/solutions/18_concurrency.rs
//
// If a check never finishes, your threads are probably waiting for each other,
// or a channel still has an open sender. Press Ctrl-C to stop it.

#![allow(unused)]

// 1. Add up the numbers in a new thread and answer with the result. (Lesson
// 185)
use std::thread;

fn sum_in_thread(numbers: Vec<i32>) -> i32 {
    todo!()
}

// 2. Start one thread for each number, let each square its number, and answer
// with the results in the original order. (Lesson 185)
fn parallel_squares(numbers: &[u64]) -> Vec<u64> {
    todo!()
}

// 3. Run the job in a thread. Answer with its result, or with None if it
// panicked. (Lesson 185)
fn run_safely(job: impl FnOnce() -> i32 + Send + 'static) -> Option<i32> {
    todo!()
}

// 4. Add up the two halves of the slice in two scoped threads, without copying
// the numbers. (Lesson 187)
fn sum_halves(numbers: &[i32]) -> i32 {
    todo!()
}

// 5. Apply the function to every number, in place. Give each chunk of up to
// `size` numbers its own scoped thread; chunks_mut gives you the chunks.
// (Lesson 187)
fn parallel_apply(numbers: &mut [i32], size: usize, f: fn(i32) -> i32) {
    todo!()
}

// 6. Start one thread per word. Each sends its word back in upper case through
// a channel. Collect everything and sort it. (Lesson 188)
use std::sync::mpsc;

fn shout_through_channel(words: Vec<String>) -> Vec<String> {
    todo!()
}

// 7. Build a pipeline out of two threads. The first doubles each number and
// sends it on; the second adds 1 and sends it on to this function. Keep the
// order. (Lesson 188)
fn pipeline(numbers: Vec<i32>) -> Vec<i32> {
    todo!()
}

// 8. Let `threads` scoped threads each add 1 to a shared counter `times`
// times. Use a Mutex. (Lesson 189)
use std::sync::{Arc, Condvar, Mutex, RwLock};

fn count_together(threads: u32, times: u32) -> u32 {
    todo!()
}

// 9. A log that can be cloned and handed to several threads. All clones write
// to the same list. `sorted` answers with a sorted copy of all entries.
// (Lesson 190)
#[derive(Clone)]
struct SharedLog {
    entries: Vec<String>, // this type is not good enough yet
}

impl SharedLog {
    fn new() -> Self {
        todo!()
    }

    fn write(&self, entry: &str) {
        todo!()
    }

    fn sorted(&self) -> Vec<String> {
        todo!()
    }
}

// 10. Settings that many threads read and few change. `set` answers with the
// old value, if there was one. (Lesson 191)
use std::collections::HashMap;

#[derive(Default)]
struct Config {
    values: RwLock<HashMap<String, String>>,
}

impl Config {
    fn get(&self, key: &str) -> Option<String> {
        todo!()
    }

    fn set(&self, key: &str, value: &str) -> Option<String> {
        todo!()
    }
}

// 11. Count how many of the numbers are prime, sharing the work between 4
// scoped threads. Count in an atomic. `is_prime` is given. (Lesson 192)
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

fn is_prime(n: u32) -> bool {
    n > 1 && (2..n).take_while(|d| d * d <= n).all(|d| n % d != 0)
}

fn count_primes(numbers: &[u32]) -> usize {
    todo!()
}

// 12. Start a worker that counts upwards until it is told to stop. `stop`
// raises the flag, waits for the thread and answers with its count. The worker
// must count at least once. (Lesson 192)
struct Worker {
    stop: Arc<AtomicBool>,
    handle: thread::JoinHandle<u64>,
}

impl Worker {
    fn start() -> Worker {
        todo!()
    }

    fn stop(self) -> u64 {
        todo!()
    }
}

// 13. Let `workers` threads share one list of jobs. Each takes a job from the
// list, runs it and takes the next, until none are left. Answer with the
// results, sorted. Do not hold the lock while a job runs. (Lesson 190)
type Job = Box<dyn FnOnce() -> i32 + Send>;

fn run_jobs(jobs: Vec<Job>, workers: usize) -> Vec<i32> {
    todo!()
}

// 14. A gate that threads wait at until it is opened. Besides the Mutex you
// need a Condvar, which is new: condvar.wait(guard) unlocks the mutex, sleeps
// until notified, and gives the guard back. It may also wake up for no reason,
// so check in a loop. notify_all wakes everyone. (Lesson 189)
#[derive(Default)]
struct Gate {
    open: Mutex<bool>,
    changed: Condvar,
}

impl Gate {
    fn wait(&self) {
        todo!()
    }

    fn open(&self) {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_sum_in_thread() {
    assert_eq!(sum_in_thread(vec![1, 2, 3]), 6);
}

#[test]
fn c02_parallel_squares() {
    assert_eq!(parallel_squares(&[3, 1, 2]), [9, 1, 4]);
}

#[test]
fn c03_run_safely() {
    assert_eq!(run_safely(|| 5), Some(5));
    assert_eq!(run_safely(|| panic!("this panic is part of the test")), None);
}

#[test]
fn c04_sum_halves() {
    assert_eq!(sum_halves(&[1, 2, 3, 4, 5]), 15);
    assert_eq!(sum_halves(&[]), 0);
}

#[test]
fn c05_parallel_apply() {
    let mut v = [1, 2, 3, 4, 5];
    parallel_apply(&mut v, 2, |n| n * 10);
    assert_eq!(v, [10, 20, 30, 40, 50]);
}

#[test]
fn c06_shout_through_channel() {
    assert_eq!(shout_through_channel(vec![String::from("b"), String::from("a")]), ["A", "B"]);
    assert_eq!(shout_through_channel(vec![]), [] as [&str; 0]);
}

#[test]
fn c07_pipeline() {
    assert_eq!(pipeline(vec![1, 2, 3]), [3, 5, 7]);
}

#[test]
fn c08_count_together() {
    assert_eq!(count_together(4, 500), 2000);
    assert_eq!(count_together(0, 5), 0);
}

#[test]
fn c09_shared_log() {
    let log = SharedLog::new();
    let handles: Vec<_> = (0..3)
        .map(|i| {
            let log = log.clone();
            thread::spawn(move || log.write(&format!("thread {i}")))
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    assert_eq!(log.sorted(), ["thread 0", "thread 1", "thread 2"]);
}

#[test]
fn c10_rw_config() {
    let config = Config::default();
    assert_eq!(config.get("theme"), None);
    assert_eq!(config.set("theme", "dark"), None);
    thread::scope(|s| {
        for _ in 0..3 {
            s.spawn(|| assert_eq!(config.get("theme").as_deref(), Some("dark")));
        }
    });
    assert_eq!(config.set("theme", "light"), Some(String::from("dark")));
}

#[test]
fn c11_is_prime() {
    assert_eq!(count_primes(&(1..=100).collect::<Vec<u32>>()), 25);
    assert_eq!(count_primes(&[]), 0);
}

#[test]
fn c12_stop_flag() {
    let worker = Worker::start();
    assert!(!worker.handle.is_finished(), "the worker must run until it is told to stop");
    assert!(worker.stop() >= 1);
}

#[test]
fn c13_run_jobs() {
    let jobs = (0..10).map(|n| Box::new(move || n * n) as Job).collect();
    assert_eq!(run_jobs(jobs, 3), [0, 1, 4, 9, 16, 25, 36, 49, 64, 81]);
    // Two jobs that wait for each other: they finish only if both run at once.
    let barrier = Arc::new(std::sync::Barrier::new(2));
    let jobs = (0..2)
        .map(|n| {
            let barrier = Arc::clone(&barrier);
            Box::new(move || {
                barrier.wait();
                n
            }) as Job
        })
        .collect();
    assert_eq!(run_jobs(jobs, 2), [0, 1]);
}

#[test]
fn c14_gate() {
    let gate = Arc::new(Gate::default());
    let passed = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..3)
        .map(|_| {
            let (gate, passed) = (Arc::clone(&gate), Arc::clone(&passed));
            thread::spawn(move || {
                gate.wait();
                passed.fetch_add(1, Ordering::SeqCst);
            })
        })
        .collect();
    thread::sleep(std::time::Duration::from_millis(30));
    assert_eq!(passed.load(Ordering::SeqCst), 0);
    gate.open();
    for handle in handles {
        handle.join().unwrap();
    }
    assert_eq!(passed.load(Ordering::SeqCst), 3);
    gate.wait(); // an open gate lets everyone through at once
}
