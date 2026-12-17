// 104: Update or insert with entry
//
// `entry` looks a key up once and lets you fill in a missing value. It returns
// a mutable reference to the value, so counting takes a single line.
//
// Run: ./run 104

use std::collections::HashMap;

fn main() {
    let mut counts = HashMap::new();
    for letter in "banana".chars() {
        *counts.entry(letter).or_insert(0) += 1;
    }
    println!("a: {}, b: {}, n: {}", counts[&'a'], counts[&'b'], counts[&'n']);

    // or_default inserts the type's empty value.
    let mut by_length: HashMap<usize, Vec<&str>> = HashMap::new();
    for word in ["fig", "kiwi", "plum", "nut"] {
        by_length.entry(word.len()).or_default().push(word);
    }
    println!("{:?} {:?}", by_length[&3], by_length[&4]);
}

// TRY IT: count how often each word appears in a sentence.
