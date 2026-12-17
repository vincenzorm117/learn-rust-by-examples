// 190: Arc: shared ownership across threads
//
// `Arc` is `Rc` with a thread-safe counter. `Arc<Mutex<T>>` is the standard
// way to share changeable data between threads that are not scoped.
//
// Run: ./run 190

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let log = Arc::new(Mutex::new(Vec::new()));

    let mut handles = Vec::new();
    for id in 0..3 {
        let log = Arc::clone(&log); // each thread owns one handle
        handles.push(thread::spawn(move || {
            log.lock().unwrap().push(id);
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }

    let mut ids = log.lock().unwrap().clone();
    ids.sort();
    println!("{ids:?}, owners left: {}", Arc::strong_count(&log));
}

// TRY IT: remove the Arc::clone line and read the error.
