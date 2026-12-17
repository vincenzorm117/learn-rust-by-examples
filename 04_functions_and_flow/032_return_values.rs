// 032: Return values
//
// The return type follows `->`. The last expression in the body, written
// without a semicolon, is the returned value. `return` exists but is normally
// used only to leave early.
//
// Run: ./run 32

fn main() {
    println!("{}", square(5));
    println!("{:?}", min_max(8, 3));
}

fn square(n: i32) -> i32 {
    n * n // no semicolon: this is the result
}

// Return a tuple to return several values.
fn min_max(a: i32, b: i32) -> (i32, i32) {
    (a.min(b), a.max(b))
}

// TRY IT: add a semicolon after `n * n` and read the error. It is a very
// common early mistake.
