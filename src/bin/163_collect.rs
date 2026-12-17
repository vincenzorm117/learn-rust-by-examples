// 163: collect
//
// `collect` gathers the items into a collection. You must say which one,
// either on the variable or with `::<>`. `_` lets the compiler fill in the
// item type.
//
// Run: ./run 163

use std::collections::{BTreeMap, HashSet};

fn main() {
    let squares: Vec<i32> = (1..=5).map(|n| n * n).collect();
    println!("{squares:?}");

    let unique = [1, 2, 2, 3].into_iter().collect::<HashSet<_>>();
    println!("{}", unique.len());

    let shout: String = "abc".chars().rev().collect();
    println!("{shout}");

    // Pairs can become a map.
    let lengths: BTreeMap<_, _> = ["fig", "banana"].iter().map(|w| (*w, w.len())).collect();
    println!("{lengths:?}");

    // let what = (1..3).collect(); // ERROR E0283: type annotations needed
}

// TRY IT: split a sentence into words and collect those longer than 3 letters.
