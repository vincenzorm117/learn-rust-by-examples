// Worked answers for quiz 18: Concurrency
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Add up the numbers in a new thread and answer with the result. (Lesson
// 185)
use std::thread;

fn sum_in_thread(numbers: Vec<i32>) -> i32 {
    thread::spawn(move || numbers.iter().sum()).join().unwrap()
}

// 2. Start one thread for each number, let each square its number, and answer
// with the results in the original order. (Lesson 185)
fn parallel_squares(numbers: &[u64]) -> Vec<u64> {
    let mut handles = Vec::new();
    for &n in numbers {
        handles.push(thread::spawn(move || n * n));
    }
    handles.into_iter().map(|handle| handle.join().unwrap()).collect()
}

// 3. Run the job in a thread. Answer with its result, or with None if it
// panicked. (Lesson 185)
fn run_safely(job: impl FnOnce() -> i32 + Send + 'static) -> Option<i32> {
    thread::spawn(job).join().ok()
}

// 4. Add up the two halves of the slice in two scoped threads, without copying
// the numbers. (Lesson 187)
fn sum_halves(numbers: &[i32]) -> i32 {
    let (left, right) = numbers.split_at(numbers.len() / 2);
    thread::scope(|s| {
        let left = s.spawn(|| left.iter().sum::<i32>());
        let right = s.spawn(|| right.iter().sum::<i32>());
        left.join().unwrap() + right.join().unwrap()
    })
}

// 5. Apply the function to every number, in place. Give each chunk of up to
// `size` numbers its own scoped thread; chunks_mut gives you the chunks.
// (Lesson 187)
fn parallel_apply(numbers: &mut [i32], size: usize, f: fn(i32) -> i32) {
    thread::scope(|s| {
        for chunk in numbers.chunks_mut(size) {
            s.spawn(move || {
                for n in chunk {
                    *n = f(*n);
                }
            });
        }
    });
}

// 6. Start one thread per word. Each sends its word back in upper case through
// a channel. Collect everything and sort it. (Lesson 188)
use std::sync::mpsc;

fn shout_through_channel(words: Vec<String>) -> Vec<String> {
    let (sender, receiver) = mpsc::channel();
    for word in words {
        let sender = sender.clone();
        thread::spawn(move || sender.send(word.to_uppercase()).unwrap());
    }
    drop(sender);
    let mut results: Vec<String> = receiver.iter().collect();
    results.sort();
    results
}

// 7. Build a pipeline out of two threads. The first doubles each number and
// sends it on; the second adds 1 and sends it on to this function. Keep the
// order. (Lesson 188)
fn pipeline(numbers: Vec<i32>) -> Vec<i32> {
    let (to_second, from_first) = mpsc::channel();
    let (to_end, from_second) = mpsc::channel();
    thread::spawn(move || {
        for n in numbers {
            to_second.send(n * 2).unwrap();
        }
    });
    thread::spawn(move || {
        for n in from_first {
            to_end.send(n + 1).unwrap();
        }
    });
    from_second.iter().collect()
}

// 8. Let `threads` scoped threads each add 1 to a shared counter `times`
// times. Use a Mutex. (Lesson 189)
use std::sync::{Arc, Condvar, Mutex, RwLock};

fn count_together(threads: u32, times: u32) -> u32 {
    let counter = Mutex::new(0);
    thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                for _ in 0..times {
                    *counter.lock().unwrap() += 1;
                }
            });
        }
    });
    counter.into_inner().unwrap()
}

// 9. A log that can be cloned and handed to several threads. All clones write
// to the same list. `sorted` answers with a sorted copy of all entries.
// (Lesson 190)
#[derive(Clone)]
struct SharedLog {
    entries: Arc<Mutex<Vec<String>>>, // shared by all clones
}

impl SharedLog {
    fn new() -> Self {
        SharedLog { entries: Arc::new(Mutex::new(Vec::new())) }
    }

    fn write(&self, entry: &str) {
        self.entries.lock().unwrap().push(entry.to_string());
    }

    fn sorted(&self) -> Vec<String> {
        let mut entries = self.entries.lock().unwrap().clone();
        entries.sort();
        entries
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
        self.values.read().unwrap().get(key).cloned()
    }

    fn set(&self, key: &str, value: &str) -> Option<String> {
        self.values.write().unwrap().insert(key.to_string(), value.to_string())
    }
}

// 11. Count how many of the numbers are prime, sharing the work between 4
// scoped threads. Count in an atomic. `is_prime` is given. (Lesson 192)
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

fn is_prime(n: u32) -> bool {
    n > 1 && (2..n).take_while(|d| d * d <= n).all(|d| n % d != 0)
}

fn count_primes(numbers: &[u32]) -> usize {
    let count = AtomicUsize::new(0);
    let size = numbers.len().div_ceil(4).max(1);
    thread::scope(|s| {
        for chunk in numbers.chunks(size) {
            let count = &count;
            s.spawn(move || {
                for &n in chunk {
                    if is_prime(n) {
                        count.fetch_add(1, Ordering::Relaxed);
                    }
                }
            });
        }
    });
    count.into_inner()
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
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        let handle = thread::spawn(move || {
            let mut count = 0;
            loop {
                count += 1;
                if flag.load(Ordering::SeqCst) {
                    return count;
                }
                thread::yield_now(); // let other threads run
            }
        });
        Worker { stop, handle }
    }

    fn stop(self) -> u64 {
        self.stop.store(true, Ordering::SeqCst);
        self.handle.join().unwrap()
    }
}

// 13. Let `workers` threads share one list of jobs. Each takes a job from the
// list, runs it and takes the next, until none are left. Answer with the
// results, sorted. Do not hold the lock while a job runs. (Lesson 190)
type Job = Box<dyn FnOnce() -> i32 + Send>;

fn run_jobs(jobs: Vec<Job>, workers: usize) -> Vec<i32> {
    let jobs = Mutex::new(jobs);
    let results = Mutex::new(Vec::new());
    thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                loop {
                    let job = jobs.lock().unwrap().pop(); // unlocked again after this line
                    let Some(job) = job else { break };
                    let result = job();
                    results.lock().unwrap().push(result);
                }
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort();
    results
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
        let mut open = self.open.lock().unwrap();
        while !*open {
            open = self.changed.wait(open).unwrap();
        }
    }

    fn open(&self) {
        *self.open.lock().unwrap() = true;
        self.changed.notify_all();
    }
}
