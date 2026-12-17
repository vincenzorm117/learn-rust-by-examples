// 186: Giving data to a thread
//
// A spawned thread might outlive the function that started it, so it may not
// borrow local variables. `move` hands ownership over instead.
//
// Run: ./run 186

use std::thread;

fn main() {
    let names = vec![String::from("Ada"), String::from("Alan")];

    // thread::spawn(|| println!("{names:?}")).join().unwrap(); // ERROR E0373: closure may outlive the current function

    let handle = thread::spawn(move || {
        println!("thread owns {names:?}");
        names // give it back through the return value
    });

    // println!("{names:?}"); // ERROR E0382: borrow of moved value

    let names = handle.join().unwrap();
    println!("back in main: {}", names.len());
}

// TRY IT: keep using `names` in main while the thread runs, by cloning it
// first.
