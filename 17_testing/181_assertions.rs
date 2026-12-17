// 181: Kinds of assertion
//
// `assert_eq!` prints both values when they differ, so it tells you more than
// `assert!`. All of them accept an extra message. Values must support
// comparison and `{:?}`.
//
// Test with: cargo test --bin 181_assertions
//
// Run: ./run 181

fn slug(title: &str) -> String {
    title.to_lowercase().replace(' ', "-")
}

fn main() {
    println!("{}", slug("Hello Big World"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_spaces() {
        assert_eq!(slug("A b"), "a-b");
        assert_ne!(slug("A b"), "A b");
    }

    #[test]
    fn has_no_spaces() {
        let result = slug("one two three");
        assert!(!result.contains(' '), "found a space in {result:?}");
    }

    #[test]
    fn floats_need_a_tolerance() {
        let sum: f64 = 0.1 + 0.2;
        assert!((sum - 0.3).abs() < 1e-9);
    }
}

// TRY IT: write a failing test for a title with two spaces in a row, then fix
// slug.
