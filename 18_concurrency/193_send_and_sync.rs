// 193: Send and Sync
//
// Two marker traits make threads safe at compile time. `Send` means that a
// value may move to another thread, and `Sync` that it may be shared by
// reference. The compiler works them out from a type's fields, so you rarely
// write them.
//
// Run: ./run 193

use std::rc::Rc;
use std::sync::Arc;
use std::thread;

fn assert_send<T: Send>(_: &T) {}
fn assert_sync<T: Sync>(_: &T) {}

fn main() {
    let arc = Arc::new(5);
    assert_send(&arc);
    assert_sync(&arc);

    let rc = Rc::new(5); // its counter is not thread-safe
    println!("{rc}");
    // assert_send(&rc); // ERROR E0277: `Rc` cannot be sent between threads safely
    // thread::spawn(move || println!("{rc}")); // ERROR E0277: the same check, in practice

    thread::spawn(move || println!("{arc}")).join().unwrap();
}

// TRY IT: find out whether Cell<i32> and Mutex<i32> are Send, Sync, both or
// neither.
//
// Next: ./quiz 18 (Concurrency)
