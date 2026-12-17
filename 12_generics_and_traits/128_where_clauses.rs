// 128: where clauses
//
// When bounds get long, move them after the signature with `where`. The
// meaning is the same.
//
// Run: ./run 128

use std::collections::HashMap;
use std::fmt::Display;
use std::hash::Hash;

fn print_counts<K, V>(counts: &HashMap<K, V>, keys: &[K])
where
    K: Hash + Eq + Display, // needed to look up a key, and to print it
    V: Display,
{
    for key in keys {
        match counts.get(key) {
            Some(value) => println!("{key}: {value}"),
            None => println!("{key}: none"),
        }
    }
}

fn main() {
    let stock = HashMap::from([("apples", 3), ("pears", 0)]);
    print_counts(&stock, &["apples", "pears", "plums"]);
}

// TRY IT: rewrite the signature without `where` and decide which version you
// prefer.
