// Worked answers for quiz 28: Sync extras
//
// There is often more than one good answer. If the tests pass, yours is fine.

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
    static GREETING: OnceLock<String> = OnceLock::new();
    GREETING.get_or_init(make_greeting)
}

// 2. A value that is worked out when it is first asked for, and kept. `get`
// calls `make` only if there is no value yet. (Lesson 242)
struct Cached {
    value: OnceLock<String>,
}

impl Cached {
    fn get(&self, make: impl FnOnce() -> String) -> &str {
        self.value.get_or_init(make)
    }
}

// 3. Is `word` one of Rust's strict keywords? Keep them in a HashSet static
// built with LazyLock from this list. (Lesson 243)
const KEYWORDS: &str = "as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while";

fn is_keyword(word: &str) -> bool {
    use std::collections::HashSet;

    static SET: LazyLock<HashSet<&str>> = LazyLock::new(|| KEYWORDS.split(' ').collect());
    SET.contains(word)
}

// 4. A countdown latch: `wait` sleeps until `count_down` has been called
// `count` times. More calls than that change nothing. (Lesson 244)
struct Latch {
    remaining: Mutex<usize>,
    reached_zero: Condvar,
}

impl Latch {
    fn new(count: usize) -> Latch {
        Latch { remaining: Mutex::new(count), reached_zero: Condvar::new() }
    }

    fn count_down(&self) {
        let mut remaining = self.remaining.lock().unwrap();
        if *remaining > 0 {
            *remaining -= 1;
            if *remaining == 0 {
                self.reached_zero.notify_all();
            }
        }
    }

    fn wait(&self) {
        let remaining = self.remaining.lock().unwrap();
        drop(self.reached_zero.wait_while(remaining, |remaining| *remaining > 0).unwrap());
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
        let items = self.items.lock().unwrap();
        let mut items = self.not_full.wait_while(items, |items| items.len() >= self.capacity).unwrap();
        items.push_back(item);
        self.not_empty.notify_one();
    }

    fn pop(&self) -> T {
        let items = self.items.lock().unwrap();
        let mut items = self.not_empty.wait_while(items, |items| items.is_empty()).unwrap();
        let item = items.pop_front().unwrap();
        self.not_full.notify_one();
        item
    }
}

// 6. Start `workers` threads. Each adds "start N" to the log, then waits
// until all have started, then adds "end N". Answer with the log: every
// start comes before every end. (Lesson 245)
fn phases(workers: usize) -> Vec<String> {
    let barrier = Barrier::new(workers);
    let log = Mutex::new(Vec::new());
    thread::scope(|s| {
        for n in 0..workers {
            let (barrier, log) = (&barrier, &log);
            s.spawn(move || {
                log.lock().unwrap().push(format!("start {n}"));
                barrier.wait();
                log.lock().unwrap().push(format!("end {n}"));
            });
        }
    });
    log.into_inner().unwrap()
}

// 7. A pipeline of two threads, joined by sync_channels with room for one
// message: the first squares each number, the second adds 1. The calling
// thread sends the numbers in and collects the results, in order.
// (Lesson 246)
fn pipeline(numbers: Vec<u64>) -> Vec<u64> {
    let (to_square, squares_in) = mpsc::sync_channel::<u64>(1);
    let (to_add, adds_in) = mpsc::sync_channel::<u64>(1);
    let (to_main, results) = mpsc::sync_channel::<u64>(1);

    let square = thread::spawn(move || {
        for n in squares_in {
            to_add.send(n * n).unwrap();
        }
    });
    let add = thread::spawn(move || {
        for n in adds_in {
            to_main.send(n + 1).unwrap();
        }
    });

    // Send from another thread: with room for only one message, sending
    // everything before receiving anything would wait forever.
    let feeder = thread::spawn(move || {
        for n in numbers {
            to_square.send(n).unwrap();
        }
    });
    let collected = results.iter().collect();
    for handle in [feeder, square, add] {
        handle.join().unwrap();
    }
    collected
}

// 8. Apply `f` to every input on a pool of `workers` threads that take jobs
// from one shared channel. Answer with the results in the order of the
// inputs. Watch where the Mutex guard is dropped. (Lesson 246)
fn parallel_map(inputs: Vec<u64>, workers: usize, f: fn(u64) -> u64) -> Vec<u64> {
    let count = inputs.len();
    let (jobs, queue) = mpsc::channel::<(usize, u64)>();
    let queue = Arc::new(Mutex::new(queue));
    let (done, results) = mpsc::channel();

    let pool: Vec<_> = (0..workers)
        .map(|_| {
            let queue = Arc::clone(&queue);
            let done = done.clone();
            thread::spawn(move || {
                // Not `while let Ok(job) = queue.lock().unwrap().recv()`: the
                // guard would then live until the end of the loop body, so
                // only one worker at a time could run f.
                loop {
                    let job = queue.lock().unwrap().recv();
                    let Ok((index, input)) = job else { break };
                    done.send((index, f(input))).unwrap();
                }
            })
        })
        .collect();
    drop(done);

    for job in inputs.into_iter().enumerate() {
        jobs.send(job).unwrap();
    }
    drop(jobs);

    let mut output = vec![0; count];
    for (index, value) in results {
        output[index] = value;
    }
    for worker in pool {
        worker.join().unwrap();
    }
    output
}
