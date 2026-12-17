// 010: Variables are immutable by default
//
// In most languages a variable can be reassigned unless you say otherwise. In
// Rust it is the reverse: without extra permission, a variable keeps its first
// value.
//
// Run: ./run 10

fn main() {
    let score = 10;
    println!("{score}");

    // score = 11; // ERROR E0384: cannot assign twice to immutable variable

    let new_score = score + 1;
    println!("{new_score}");
}

// TRY IT: uncomment the assignment and read the whole error, including the
// suggested fix.
