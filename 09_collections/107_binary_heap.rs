// 107: BinaryHeap: largest first
//
// A priority queue: `pop` always returns the largest item. Wrap items in
// `Reverse` to get the smallest first. Tuples compare by their first part,
// which makes a handy priority.
//
// Run: ./run 107

use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn main() {
    let mut tasks = BinaryHeap::new();
    tasks.push((2, "write"));
    tasks.push((9, "fix outage"));
    tasks.push((5, "review"));

    println!("next: {:?}", tasks.peek());
    while let Some((priority, name)) = tasks.pop() {
        println!("{priority} {name}");
    }

    let mut smallest = BinaryHeap::from([Reverse(8), Reverse(3), Reverse(6)]);
    println!("{:?}", smallest.pop());
}

// TRY IT: use a heap to print the three largest numbers of a list.
//
// Next: ./quiz 9 (Collections)
