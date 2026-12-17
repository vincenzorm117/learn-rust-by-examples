// 192: Atomics: numbers without a lock
//
// Atomic types can be changed by several threads at once through a plain `&`.
// They suit counters and flags. The `Ordering` argument controls how
// surrounding memory operations are ordered: `Relaxed` is enough for a lone
// counter, and `SeqCst` is the strictest.
//
// Run: ./run 192

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::thread;

static VISITS: AtomicU32 = AtomicU32::new(0); // a static needs no Arc

fn main() {
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..1000 {
                    VISITS.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!("{}", VISITS.load(Ordering::Relaxed));

    let started = AtomicBool::new(false);
    println!("{}", started.swap(true, Ordering::SeqCst)); // returns the old value
    println!("{}", started.swap(true, Ordering::SeqCst));
}

// TRY IT: replace fetch_add with a separate load and store. Is the total still
// 4000?
