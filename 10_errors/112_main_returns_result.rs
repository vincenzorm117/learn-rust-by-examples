// 112: main can return a Result
//
// If `main` returns an `Err`, Rust prints it and exits with code 1. This lets
// you use `?` directly in `main`.
//
// This program exits with code 1 on purpose.
//
// Run: ./run 112

use std::num::ParseIntError;

fn main() -> Result<(), ParseIntError> {
    let good: i32 = "10".parse()?;
    println!("{good}");

    let bad: i32 = "ten".parse()?; // main ends here
    println!("{bad}");

    Ok(()) // success, with nothing to report
}

// TRY IT: fix the text so that the program succeeds, then check the exit code
// with `echo $?`.
