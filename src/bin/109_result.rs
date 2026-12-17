// 109: Result: success or an error
//
// Rust has no exceptions. A function that can fail returns `Result<T, E>`, an
// enum with the variants `Ok(value)` and `Err(error)`. The signature shows
// that it can fail, and the compiler warns if you ignore it.
//
// Run: ./run 109

fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("cannot divide by zero"));
    }
    Ok(a / b)
}

fn main() {
    for divisor in [2, 0] {
        match divide(10, divisor) {
            Ok(value) => println!("got {value}"),
            Err(message) => println!("failed: {message}"),
        }
    }

    // Methods like those of Option exist here too.
    println!("{}", divide(1, 0).unwrap_or(-1));
    println!("{}", divide(1, 1).is_ok());
}

// TRY IT: call divide(1, 0); on a line by itself and read the warning.
