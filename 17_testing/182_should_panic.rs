// 182: Testing for panics, and ignoring tests
//
// `#[should_panic]` passes only if the code panics; `expected` also checks
// part of the message. `#[ignore]` skips slow tests unless you ask for them.
//
// Test with: cargo test --bin 182_should_panic
//
// Run: ./run 182

fn percentage(part: u32, whole: u32) -> u32 {
    assert!(whole != 0, "whole must not be zero");
    part * 100 / whole
}

fn main() {
    println!("{}%", percentage(3, 4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "must not be zero")]
    fn rejects_zero() {
        percentage(1, 0);
    }

    #[test]
    #[ignore = "slow"]
    fn exhaustive() {
        for whole in 1..2000 {
            for part in 0..=whole {
                assert!(percentage(part, whole) <= 100);
            }
        }
    }
}

// TRY IT: run the ignored test with: cargo test --bin 182_should_panic --
// --ignored
