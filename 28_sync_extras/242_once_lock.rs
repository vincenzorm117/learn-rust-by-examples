// 242: OnceLock: set once, read many times
//
// A OnceLock<T> starts empty and can be filled exactly once, even if several
// threads try at the same time. After that it only hands out &T. That makes
// it a safe way to have a global value that is computed at run time, like
// settings read at start-up: no unsafe, no static mut (lesson 207).
//
// Run: ./run 242

use std::sync::OnceLock;
use std::thread;

#[derive(Debug)]
struct Settings {
    name: String,
    verbose: bool,
}

static SETTINGS: OnceLock<Settings> = OnceLock::new();

fn settings() -> &'static Settings {
    // The closure runs only the first time; later calls just read.
    SETTINGS.get_or_init(|| {
        println!("(reading settings)");
        Settings { name: std::env::var("USER").unwrap_or_default(), verbose: true }
    })
}

fn main() {
    println!("{:?}", SETTINGS.get()); // None: not filled yet

    thread::scope(|s| {
        for id in 0..3 {
            s.spawn(move || println!("thread {id} sees verbose = {}", settings().verbose));
        }
    });
    println!("{}", !settings().name.is_empty());

    // set fills it only if it is empty, and otherwise gives the value back.
    let other = Settings { name: "other".into(), verbose: false };
    println!("{:?}", SETTINGS.set(other).map_err(|rejected| rejected.name));

    // Not only for statics: a field that is computed when first needed.
    let cache: OnceLock<u64> = OnceLock::new();
    for _ in 0..3 {
        let value = cache.get_or_init(|| {
            println!("(computing)");
            (1..=20).product()
        });
        println!("{value}");
    }
}

// TRY IT: make `settings` read VERBOSE from the environment, and print a
// message from several functions only if it is set.
