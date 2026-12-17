// 183: Tests that return a Result
//
// A test may return a `Result`, and it fails on `Err`. This lets you use `?`
// instead of a chain of `unwrap` calls.
//
// Test with: cargo test --bin 183_tests_with_result
//
// Run: ./run 183

use std::num::ParseIntError;

fn parse_pair(text: &str) -> Result<(i32, i32), ParseIntError> {
    let (a, b) = text.split_once(',').unwrap_or((text, "0"));
    Ok((a.trim().parse()?, b.trim().parse()?))
}

fn main() {
    println!("{:?}", parse_pair("3, 4"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_both() -> Result<(), ParseIntError> {
        let (a, b) = parse_pair("3, 4")?;
        assert_eq!(a + b, 7);
        Ok(())
    }

    #[test]
    fn reports_bad_numbers() {
        assert!(parse_pair("3, x").is_err());
    }
}

// TRY IT: run only one test by adding part of its name: cargo test --bin
// 183_tests_with_result bad
//
// Next: ./quiz 17 (Testing)
