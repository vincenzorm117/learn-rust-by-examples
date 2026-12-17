// 194: async functions do nothing by themselves
//
// Calling an `async fn` does not run it. It returns a future, a value that
// describes the work. Something must drive the future, and that is the job of
// an executor. Rust ships without one; most projects use the `tokio` crate.
//
// Run: ./run 194

async fn compute() -> i32 {
    println!("now running");
    42
}

fn main() {
    let future = compute();
    println!("compute() was called, but nothing ran");
    println!("the future is {} byte(s) of state", size_of_val(&future));

    drop(future); // dropping it cancels the work: it never runs
    println!("done");

    // let n: i32 = compute(); // ERROR E0308: expected `i32`, found future
}

// TRY IT: write compute(); on a line by itself and read the warning.
