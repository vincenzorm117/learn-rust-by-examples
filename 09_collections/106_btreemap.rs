// 106: BTreeMap: a sorted map
//
// A `BTreeMap` has nearly the same methods as `HashMap` but keeps its keys in
// order. Choose it when you need sorted output or lookups by range. `BTreeSet`
// is the matching set.
//
// Run: ./run 106

use std::collections::BTreeMap;

fn main() {
    let mut events = BTreeMap::new();
    events.insert(1969, "moon landing");
    events.insert(1815, "Ada Lovelace born");
    events.insert(2015, "Rust 1.0");

    for (year, event) in &events {
        println!("{year}: {event}"); // always in key order
    }

    println!("{:?}", events.first_key_value());
    for (year, _) in events.range(1900..) {
        println!("after 1900: {year}");
    }
}

// TRY IT: redo the letter count from lesson 104 with a BTreeMap and print it
// in order.
