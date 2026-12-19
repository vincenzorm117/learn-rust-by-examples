// 245: Barrier: waiting for each other
//
// A Barrier for n threads makes each thread that calls wait() sleep until all
// n have arrived; then they all go on. It splits work into phases: nobody
// starts phase 2 before everyone has finished phase 1. One of the threads is
// told it is the "leader", which is handy for work that must happen once
// between phases.
//
// Run: ./run 245

use std::sync::{Barrier, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    let workers = 3;
    let barrier = Barrier::new(workers);
    let results = Mutex::new(Vec::new());

    thread::scope(|s| {
        for id in 0..workers {
            let (barrier, results) = (&barrier, &results);
            s.spawn(move || {
                // Phase 1: each takes a different time.
                thread::sleep(Duration::from_millis(30 * (workers - id) as u64));
                println!("worker {id} finished phase 1");
                results.lock().unwrap().push(id * 10);

                let wait = barrier.wait();
                if wait.is_leader() {
                    println!("-- everyone is done with phase 1: {:?}", results.lock().unwrap());
                }
                barrier.wait(); // a Barrier can be used again

                // Phase 2 can rely on all results from phase 1.
                let total: usize = results.lock().unwrap().iter().sum();
                println!("worker {id} starts phase 2, total = {total}");
            });
        }
    });
}

// TRY IT: what happens with Barrier::new(workers + 1)? Predict, then try,
// and press Ctrl-C.
