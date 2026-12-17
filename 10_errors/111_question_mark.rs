// 111: Passing errors up with ?
//
// `?` after a `Result` gives you the value if it is `Ok`. If it is `Err`, the
// function returns that error at once. It replaces a whole `match`, and it
// only works in functions that return a compatible type.
//
// Run: ./run 111

use std::num::ParseIntError;

fn add_text(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let a: i32 = a.parse()?;
    let b: i32 = b.parse()?;
    Ok(a + b)
}

// The first line of add_text, written out in full:
fn parse_long_way(a: &str) -> Result<i32, ParseIntError> {
    let a: i32 = match a.parse() {
        Ok(value) => value,
        Err(error) => return Err(error),
    };
    Ok(a)
}

fn main() {
    println!("{:?}", add_text("1", "2"));
    println!("{:?}", add_text("1", "two"));
    println!("{:?}", parse_long_way("5"));

    // let n: i32 = "1".parse()?; // ERROR E0277: main here does not return a Result
}

// TRY IT: write a function that parses and multiplies three numbers.
