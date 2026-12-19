// Quiz 28: Sync extras (lessons 242-246)
//
// Replace each todo!() with your own code, then run: ./quiz 28
// Check just one challenge, such as number 3: ./quiz 28 3
// Worked answers: quiz_answers.rs, next to this file
//
// A mistake with a Condvar or a Barrier can make a test wait forever. If a
// challenge seems to hang, press Ctrl-C and check it alone: ./quiz 28 4

#![allow(unused)]

use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Barrier, Condvar, LazyLock, Mutex, OnceLock};
use std::thread;

// 1. Answer the shared greeting, made by calling make_greeting() only the
// first time, even when many threads ask at once. Use a OnceLock static.
// (Lesson 242)
static MADE: AtomicUsize = AtomicUsize::new(0);

fn make_greeting() -> String {
    MADE.fetch_add(1, Ordering::SeqCst);
    "hello from a OnceLock".to_string()
}

fn greeting() -> &'static str {
    todo!()
}

// 2. A value that is worked out when it is first asked for, and kept. `get`
// calls `make` only if there is no value yet. (Lesson 242)
struct Cached {
    value: OnceLock<String>,
}

impl Cached {
    fn get(&self, make: impl FnOnce() -> String) -> &str {
        todo!()
    }
}

// 3. Is `word` one of Rust's strict keywords? Keep them in a HashSet static
// built with LazyLock from this list. (Lesson 243)
const KEYWORDS: &str = "as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while";

fn is_keyword(word: &str) -> bool {
    todo!()
}

// 4. A countdown latch: `wait` sleeps until `count_down` has been called
// `count` times. More calls than that change nothing. (Lesson 244)
struct Latch {
    remaining: Mutex<usize>,
    reached_zero: Condvar,
}

impl Latch {
    fn new(count: usize) -> Latch {
        todo!()
    }

    fn count_down(&self) {
        todo!()
    }

    fn wait(&self) {
        todo!()
    }
}

// 5. A queue with room for `capacity` items. `push` waits while it is full,
// and `pop` waits while it is empty. Use one Mutex and two Condvars.
// (Lesson 244)
struct BoundedQueue<T> {
    items: Mutex<VecDeque<T>>,
    capacity: usize,
    not_full: Condvar,
    not_empty: Condvar,
}

impl<T> BoundedQueue<T> {
    fn new(capacity: usize) -> Self {
        BoundedQueue { items: Mutex::new(VecDeque::new()), capacity, not_full: Condvar::new(), not_empty: Condvar::new() }
    }

    fn push(&self, item: T) {
        todo!()
    }

    fn pop(&self) -> T {
        todo!()
    }
}

// 6. Start `workers` threads. Each adds "start N" to the log, then waits
// until all have started, then adds "end N". Answer with the log: every
// start comes before every end. (Lesson 245)
fn phases(workers: usize) -> Vec<String> {
    todo!()
}

// 7. A pipeline of two threads, joined by sync_channels with room for one
// message: the first squares each number, the second adds 1. The calling
// thread sends the numbers in and collects the results, in order.
// (Lesson 246)
fn pipeline(numbers: Vec<u64>) -> Vec<u64> {
    todo!()
}

// 8. Apply `f` to every input on a pool of `workers` threads that take jobs
// from one shared channel. Answer with the results in the order of the
// inputs. Watch where the Mutex guard is dropped. (Lesson 246)
fn parallel_map(inputs: Vec<u64>, workers: usize, f: fn(u64) -> u64) -> Vec<u64> {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

use std::time::Duration;

#[test]
fn c01_greeting() {
    let all: Vec<&str> = thread::scope(|s| {
        let handles: Vec<_> = (0..8).map(|_| s.spawn(greeting)).collect();
        handles.into_iter().map(|handle| handle.join().unwrap()).collect()
    });
    assert!(all.iter().all(|g| *g == "hello from a OnceLock"));
    assert_eq!(MADE.load(Ordering::SeqCst), 1, "make_greeting ran more than once");
}

#[test]
fn c02_cached() {
    let cached = Cached { value: OnceLock::new() };
    let mut calls = 0;
    assert_eq!(cached.get(|| { calls += 1; "first".to_string() }), "first");
    assert_eq!(cached.get(|| { calls += 1; "second".to_string() }), "first");
    assert_eq!(calls, 1);
}

#[test]
fn c03_is_keyword() {
    for word in ["fn", "match", "Self", "while", "async"] {
        assert!(is_keyword(word), "{word}");
    }
    for word in ["main", "self_", "Fn", "", "string"] {
        assert!(!is_keyword(word), "{word}");
    }
}

#[test]
fn c04_latch() {
    let latch = Latch::new(3);
    let done = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..3 {
            s.spawn(|| {
                thread::sleep(Duration::from_millis(20));
                done.fetch_add(1, Ordering::SeqCst);
                latch.count_down();
            });
        }
        latch.wait();
        assert_eq!(done.load(Ordering::SeqCst), 3, "wait returned too early");
    });
    latch.count_down(); // one too many: nothing happens
    latch.wait(); // already zero: returns at once
    Latch::new(0).wait();
}

#[test]
fn c05_bounded_queue() {
    let queue = BoundedQueue::new(2);
    let most = AtomicUsize::new(0);
    thread::scope(|s| {
        s.spawn(|| {
            for n in 0..50 {
                queue.push(n);
                most.fetch_max(queue.items.lock().unwrap().len(), Ordering::SeqCst);
            }
        });
        let received: Vec<i32> = (0..50).map(|_| queue.pop()).collect();
        assert_eq!(received, (0..50).collect::<Vec<_>>());
    });
    assert!(most.load(Ordering::SeqCst) <= 2, "the queue held more than its capacity");
}

#[test]
fn c06_phases() {
    let log = phases(5);
    assert_eq!(log.len(), 10);
    let last_start = log.iter().rposition(|line| line.starts_with("start")).unwrap();
    let first_end = log.iter().position(|line| line.starts_with("end")).unwrap();
    assert!(last_start < first_end, "{log:?}");
    for n in 0..5 {
        assert!(log.contains(&format!("start {n}")) && log.contains(&format!("end {n}")));
    }
}

#[test]
fn c07_pipeline() {
    assert_eq!(pipeline(vec![1, 2, 3, 10]), [2, 5, 10, 101]);
    assert_eq!(pipeline((0..1000).collect()).len(), 1000);
    assert!(pipeline(Vec::new()).is_empty());
}

static THREADS_SEEN: Mutex<Vec<thread::ThreadId>> = Mutex::new(Vec::new());

fn slow_double(n: u64) -> u64 {
    THREADS_SEEN.lock().unwrap().push(thread::current().id());
    thread::sleep(Duration::from_millis(10));
    n * 2
}

#[test]
fn c08_parallel_map() {
    let start = std::time::Instant::now();
    assert_eq!(parallel_map((1..=12).collect(), 4, slow_double), (1..=12).map(|n| n * 2).collect::<Vec<_>>());
    assert!(start.elapsed() < Duration::from_millis(100), "the jobs did not run in parallel");
    let mut seen = THREADS_SEEN.lock().unwrap().clone();
    seen.sort_by_key(|id| format!("{id:?}"));
    seen.dedup();
    assert!(seen.len() > 1 && !seen.contains(&thread::current().id()), "use worker threads");
    assert!(parallel_map(Vec::new(), 2, slow_double).is_empty());
}
