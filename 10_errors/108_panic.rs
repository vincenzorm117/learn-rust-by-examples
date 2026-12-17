// 108: panic!: giving up
//
// A panic reports a message, cleans up and ends the program. It is meant for
// bugs, meaning situations that should be impossible. Expected problems, such
// as a missing file, use `Result`, which starts in the next lesson.
//
// This program exits with code 101 on purpose.
//
// Run: ./run 108

fn main() {
    println!("{}", average(&[1.0, 2.0, 6.0]));
    println!("{}", average(&[]));
    println!("never reached");
}

fn average(values: &[f64]) -> f64 {
    if values.is_empty() {
        panic!("average of nothing");
    }
    let mut total = 0.0;
    for value in values {
        total += value;
    }
    total / values.len() as f64
}

// TRY IT: run `RUST_BACKTRACE=1 ./run 108` to see which calls led to the
// panic. Then try assert!(!values.is_empty()) instead of the if.
