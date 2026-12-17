// 044: Functions that never return
//
// The return type `!` means the function never comes back: it exits, panics or
// loops forever. Since no value is ever produced, such a call fits wherever
// any type is expected.
//
// This program exits with code 3 on purpose.
//
// Run: ./run 44

fn main() {
    let n = 5;

    // One branch is an i32, the other never finishes, so this is fine.
    let half = if n % 2 == 0 { n / 2 } else { give_up("n is odd") };

    println!("half is {half}");
}

fn give_up(reason: &str) -> ! {
    println!("giving up: {reason}");
    std::process::exit(3)
}

// TRY IT: make n even and run it again. Then try changing `!` to `i32`: why
// does that still compile?
//
// Next: ./quiz 4 (Functions and control flow)
