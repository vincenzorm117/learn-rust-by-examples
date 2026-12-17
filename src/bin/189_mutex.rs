// 189: Mutex: one thread at a time
//
// A `Mutex` contains the data it protects, so it is impossible to reach the
// data without locking. `lock` returns a guard that acts like a `&mut`, and
// dropping the guard unlocks.
//
// Run: ./run 189

use std::sync::Mutex;
use std::thread;

fn main() {
    let counter = Mutex::new(0);

    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..1000 {
                    // unwrap: lock fails only if another thread panicked
                    // while holding it
                    *counter.lock().unwrap() += 1;
                } // each guard is dropped at the end of its line
            });
        }
    });

    println!("{}", counter.lock().unwrap());

    {
        let mut guard = counter.lock().unwrap();
        *guard = 0;
    } // unlocked here
    println!("{}", counter.into_inner().unwrap());
}

// TRY IT: what happens if one thread locks the same Mutex twice without
// dropping the first guard? Try it, and press Ctrl-C.
