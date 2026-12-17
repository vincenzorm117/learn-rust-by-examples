// 207: static mut, and what to use instead
//
// A `static mut` can be changed from anywhere, so any use of it is `unsafe`:
// two threads could touch it at once. You will see it in old or low-level
// code. In your own code, use an atomic, a `Mutex`, or `OnceLock` for a value
// that is set once.
//
// Run: ./run 207

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

static mut OLD_STYLE: u32 = 0;

static COUNT: AtomicU32 = AtomicU32::new(0);
static NAMES: Mutex<Vec<&str>> = Mutex::new(Vec::new());
static CONFIG: OnceLock<String> = OnceLock::new();

fn main() {
    // SAFETY: this program has only one thread.
    let value = unsafe {
        OLD_STYLE += 1;
        OLD_STYLE
    };
    println!("{value}");

    // No unsafe needed for any of these.
    COUNT.fetch_add(1, Ordering::Relaxed);
    NAMES.lock().unwrap().push("Ada");
    let config = CONFIG.get_or_init(|| String::from("loaded once"));
    println!("{} {:?} {config}", COUNT.load(Ordering::Relaxed), NAMES.lock().unwrap());

    // OLD_STYLE += 1; // ERROR E0133: use of mutable static is unsafe
}

// TRY IT: call get_or_init a second time with different text and print the
// result.
//
// Next: ./quiz 21 (Unsafe Rust)
