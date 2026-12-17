// 244: Condvar: waiting until something is true
//
// Sometimes a thread must wait until another one changes some data: a queue
// gets an item, a task finishes. Checking in a loop wastes the processor. A
// Condvar (condition variable) lets a thread sleep until another one calls
// notify_one or notify_all.
//
// A Condvar always works with a Mutex: wait gives up the lock while sleeping,
// and takes it back when woken. Threads can wake up without a notify, so
// always check the condition again; wait_while does that for you.
//
// Run: ./run 244

use std::collections::VecDeque;
use std::sync::{Condvar, Mutex};
use std::thread;
use std::time::Duration;

// A queue that a consumer can wait on.
struct Queue {
    items: Mutex<VecDeque<String>>,
    not_empty: Condvar,
}

impl Queue {
    fn push(&self, item: String) {
        self.items.lock().unwrap().push_back(item);
        self.not_empty.notify_one(); // wake one waiting thread
    }

    fn pop(&self) -> String {
        let items = self.items.lock().unwrap();
        // Sleeps (without holding the lock) while the queue is empty.
        let mut items = self.not_empty.wait_while(items, |items| items.is_empty()).unwrap();
        items.pop_front().unwrap()
    }
}

fn main() {
    let queue = Queue { items: Mutex::new(VecDeque::new()), not_empty: Condvar::new() };

    thread::scope(|s| {
        s.spawn(|| {
            loop {
                let item = queue.pop();
                if item == "stop" {
                    break;
                }
                println!("consumer got {item}");
            }
        });

        for word in ["one", "two", "three", "stop"] {
            thread::sleep(Duration::from_millis(50));
            println!("producer sends {word}");
            queue.push(word.to_string());
        }
    });

    // A flag that one thread waits for, with a time limit.
    let ready = Mutex::new(false);
    let changed = Condvar::new();
    thread::scope(|s| {
        s.spawn(|| {
            thread::sleep(Duration::from_millis(100));
            *ready.lock().unwrap() = true;
            changed.notify_all();
        });
        let guard = ready.lock().unwrap();
        let (guard, result) = changed.wait_timeout_while(guard, Duration::from_secs(1), |ready| !*ready).unwrap();
        println!("ready: {}, timed out: {}", *guard, result.timed_out());
    });
}

// TRY IT: start two consumers. How must "stop" change so that both end?
