// 116: Letting ? convert errors
//
// `?` can also convert one error type into another, if you have described the
// conversion with `From`. The `impl ... for ...` form is a trait
// implementation, which lesson 126 explains; here, read it as "how to make one
// from the other".
//
// Run: ./run 116

use std::num::{ParseFloatError, ParseIntError};

#[derive(Debug)]
#[allow(dead_code)] // the inner errors are only printed
enum OrderError {
    BadCount(ParseIntError),
    BadPrice(ParseFloatError),
}

impl From<ParseIntError> for OrderError {
    fn from(error: ParseIntError) -> Self {
        OrderError::BadCount(error)
    }
}

impl From<ParseFloatError> for OrderError {
    fn from(error: ParseFloatError) -> Self {
        OrderError::BadPrice(error)
    }
}

fn total(count: &str, price: &str) -> Result<f64, OrderError> {
    let count: u32 = count.parse()?; // ParseIntError becomes OrderError
    let price: f64 = price.parse()?; // so does ParseFloatError
    Ok(count as f64 * price)
}

fn main() {
    println!("{:?}", total("3", "2.5"));
    println!("{:?}", total("x", "2.5"));
    println!("{:?}", total("3", "cheap"));
}

// TRY IT: delete one of the impl blocks and read the error that ? now
// produces.
