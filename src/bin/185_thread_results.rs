// 185: Getting a result from a thread
//
// The closure's return value comes back through `join`. If the thread
// panicked, `join` returns an `Err` and the rest of the program carries on.
//
// Run: ./run 185

use std::thread;

fn main() {
    let mut handles = Vec::new();
    for n in 1..=3_u64 {
        // move copies n into each closure
        handles.push(thread::spawn(move || (1..=n * 1000).sum::<u64>()));
    }
    for handle in handles {
        println!("{}", handle.join().unwrap());
    }

    let failing = thread::spawn(|| {
        let empty: Vec<i32> = Vec::new();
        empty[0] // panics in that thread only
    });
    println!("thread failed: {}", failing.join().is_err());
}

// TRY IT: add up 1 to 4,000,000 using four threads with a quarter of the range
// each.
