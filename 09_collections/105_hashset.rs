// 105: HashSet: unique values
//
// A set stores each value at most once and can tell quickly whether it
// contains something. Sets also support union, intersection and difference.
//
// Run: ./run 105

use std::collections::HashSet;

fn main() {
    let mut seen = HashSet::new();
    for n in [1, 2, 1, 3, 2] {
        // insert returns false if the value was already there
        if !seen.insert(n) {
            println!("{n} is a repeat");
        }
    }
    println!("{} different values", seen.len());

    let a = HashSet::from([1, 2, 3]);
    let b = HashSet::from([3, 4]);
    println!("{:?}", a.intersection(&b));
    println!("{}", a.union(&b).count());
    println!("{}", a.contains(&2));
}

// TRY IT: check whether a word has any repeated letters.
