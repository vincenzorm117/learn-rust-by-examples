// 102: VecDeque: a queue
//
// Removing from the front of a `Vec` shifts every element. `VecDeque` is fast
// at both ends, which makes it the right choice for queues. It is not
// available by default, so `use` brings it in (lesson 120).
//
// Run: ./run 102

use std::collections::VecDeque;

fn main() {
    let mut queue = VecDeque::new();
    queue.push_back("first");
    queue.push_back("second");
    queue.push_front("urgent");
    println!("{queue:?}");

    while let Some(job) = queue.pop_front() {
        println!("working on {job}");
    }
}

// TRY IT: keep only the last 3 values seen while looping over 1..=10.
