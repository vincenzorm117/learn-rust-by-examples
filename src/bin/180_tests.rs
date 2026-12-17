// 180: Writing a test
//
// A function marked `#[test]` is run by `cargo test` and passes unless it
// panics. Tests usually sit in a module in the same file. `#[cfg(test)]`
// leaves that module out of normal builds.
//
// Test with: cargo test --bin 180_tests
//
// Run: ./run 180

fn is_leap_year(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn main() {
    println!("{}", is_leap_year(2024));
    println!("now run: cargo test --bin 180_tests");
}

#[cfg(test)]
mod tests {
    use super::*; // everything from the surrounding file, private items too

    #[test]
    fn divisible_by_four() {
        assert!(is_leap_year(2024));
    }

    #[test]
    fn centuries() {
        assert!(!is_leap_year(1900));
        assert!(is_leap_year(2000));
    }
}

// TRY IT: break is_leap_year on purpose and look at the test output.
