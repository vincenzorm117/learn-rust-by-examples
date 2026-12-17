// 184: Starting a thread
//
// `thread::spawn` runs a closure in a new thread of the operating system.
// `join` waits for it to finish. Without `join`, the program may end before
// the thread does.
//
// Run: ./run 184

use std::thread;
use std::time::Duration;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..=3 {
            println!("  worker {i}");
            thread::sleep(Duration::from_millis(5));
        }
    });

    for i in 1..=3 {
        println!("main {i}");
        thread::sleep(Duration::from_millis(5));
    }

    handle.join().unwrap();
    println!("both finished");
}

// TRY IT: run it several times: the order can change. Then remove the join and
// the sleep in main.
