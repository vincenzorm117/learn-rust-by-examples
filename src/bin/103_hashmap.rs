// 103: HashMap: look up by key
//
// A `HashMap<K, V>` stores values by key. Looking up returns an `Option`,
// since the key may be missing. The order when looping is random and changes
// between runs.
//
// Run: ./run 103

use std::collections::HashMap;

fn main() {
    let mut ages = HashMap::new();
    ages.insert("Ada", 36);
    ages.insert("Alan", 41);

    println!("{:?}", ages.get("Ada"));
    println!("{:?}", ages.get("Bob"));
    println!("{}", ages["Alan"]); // panics if the key is missing

    let previous = ages.insert("Ada", 37); // replaces, returns the old value
    println!("{previous:?}");

    ages.remove("Alan");
    println!("{} {}", ages.len(), ages.contains_key("Alan"));

    for (name, age) in &ages {
        println!("{name}: {age}");
    }
}

// TRY IT: build a map with HashMap::from([("a", 1), ("b", 2)]) and print it a
// few times.
