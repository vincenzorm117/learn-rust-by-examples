// 243: LazyLock: a static computed on first use
//
// Statics must be built at compile time, so `static WORDS: HashMap = ...`
// is not possible: HashMap::new is not const, and filling a map takes code.
// LazyLock holds the code instead, and runs it the first time the static is
// used, once, even with many threads. After that it acts like the value
// itself (it implements Deref, lesson 172).
//
// LazyCell is the same for a single thread, without the locking.
//
// Run: ./run 243

use std::collections::HashMap;
use std::sync::LazyLock;

// static NUMBERS: HashMap<&str, u32> = HashMap::new(); // ERROR E0015: cannot call non-const function in statics

static NUMBERS: LazyLock<HashMap<&str, u32>> = LazyLock::new(|| {
    println!("(building the map)");
    HashMap::from([("one", 1), ("two", 2), ("three", 3), ("four", 4)])
});

static PRIMES: LazyLock<Vec<u32>> = LazyLock::new(|| {
    (2..100).filter(|&n| (2..n).all(|d| n % d != 0)).collect()
});

fn number(word: &str) -> Option<u32> {
    NUMBERS.get(word).copied() // NUMBERS acts like the HashMap
}

fn main() {
    println!("start");
    println!("{:?}", number("three"));
    println!("{:?}", number("seven"));
    println!("{} primes below 100, the last is {:?}", PRIMES.len(), PRIMES.last());

    // Several threads: the map is still built only once.
    std::thread::scope(|s| {
        for word in ["one", "four"] {
            s.spawn(move || println!("{word} = {:?}", number(word)));
        }
    });
}

// TRY IT: add a LazyLock<String> that holds the program's start time,
// formatted, and print it from two places.
