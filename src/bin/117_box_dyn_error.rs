// 117: Box<dyn Error>: any error at all
//
// When callers only need to report a failure, `Box<dyn Error>` accepts every
// standard error type, and text too. It is common in small programs. (`Box` is
// lesson 170, `dyn` is lesson 131.)
//
// Run: ./run 117

use std::error::Error;

fn total(count: &str, price: &str) -> Result<f64, Box<dyn Error>> {
    let count: u32 = count.parse()?;
    let price: f64 = price.parse()?;
    if price < 0.0 {
        return Err("price is negative".into()); // text becomes an error
    }
    Ok(count as f64 * price)
}

fn main() {
    for (count, price) in [("3", "2.5"), ("x", "1"), ("3", "y"), ("3", "-1")] {
        match total(count, price) {
            Ok(total) => println!("total {total}"),
            Err(error) => println!("error: {error}"),
        }
    }
}

// TRY IT: make main return Result<(), Box<dyn Error>> and use ? on one of the
// calls.
