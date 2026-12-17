// 191: RwLock: many readers or one writer
//
// A `RwLock` lets any number of threads read together and gives a writer sole
// access. It is the thread-safe counterpart of `RefCell`. It pays off when
// reads are long and writes rare; otherwise a `Mutex` is simpler.
//
// Run: ./run 191

use std::sync::RwLock;
use std::thread;

fn main() {
    let setting = RwLock::new(String::from("light"));

    {
        let a = setting.read().unwrap();
        let b = setting.read().unwrap(); // two readers at once
        println!("{a} {b}");
        println!("can write: {}", setting.try_write().is_ok());
    }

    thread::scope(|s| {
        s.spawn(|| *setting.write().unwrap() = String::from("dark"));
    });

    println!("{}", setting.read().unwrap());
}

// TRY IT: start five reading threads and one writing thread, and print what
// each reader sees.
