// Worked answers for quiz 17: Testing
//
// There is often more than one good answer. If the tests pass, yours is fine.

/// Does this check panic?
fn catches(check: impl FnOnce() + std::panic::UnwindSafe) -> bool {
    std::panic::catch_unwind(check).is_err()
}

// 1. Check a function that should answer with the larger of two numbers.
// (Lesson 180)
fn check_max(max: fn(i32, i32) -> i32) {
    assert_eq!(max(1, 2), 2);
    assert_eq!(max(2, 1), 2);
    assert_eq!(max(-5, -3), -3);
}

// 2. Check a function that should tell whether a year is a leap year:
// divisible by 4, except for centuries, which must be divisible by 400.
// (Lesson 180)
fn check_leap_year(is_leap: fn(u32) -> bool) {
    assert!(is_leap(2024));
    assert!(!is_leap(2023));
    assert!(!is_leap(1900));
    assert!(is_leap(2000));
}

// 3. Check a function that should cut a text down to at most `limit`
// characters (not bytes), and leave shorter texts alone. (Lesson 181)
fn check_truncate(truncate: fn(&str, usize) -> String) {
    assert_eq!(truncate("hello", 3), "hel");
    assert_eq!(truncate("hi", 5), "hi");
    assert_eq!(truncate("hello", 5), "hello");
    assert_eq!(truncate("hello", 0), "");
    assert_eq!(truncate("ééé", 2), "éé");
}

// 4. Check a function that should compute an average as an f64. Remember that
// floats need a tolerance: the correct version may be off by a tiny amount.
// (Lesson 181)
fn check_average(average: fn(&[f64]) -> f64) {
    assert!((average(&[1.0, 2.0]) - 1.5).abs() < 1e-9);
    assert!((average(&[0.1, 0.2, 0.3]) - 0.2).abs() < 1e-9);
    assert!((average(&[4.0]) - 4.0).abs() < 1e-9);
}

// 5. Check that a function panics when the divisor is 0, and works normally
// otherwise. Since this is not a #[test], use `catches` from the top of this
// file in place of #[should_panic]. (Lesson 182)
fn check_divide_panics(divide: fn(i32, i32) -> i32) {
    assert_eq!(divide(6, 3), 2);
    assert!(catches(|| {
        divide(1, 0);
    }));
}

// 6. Check a parser for text like "3,4". Use ? on the calls that should work,
// and is_err for those that should not. (Lesson 183)
type Pair = Result<(i32, i32), String>;

fn check_parse_pair(parse: fn(&str) -> Pair) -> Result<(), String> {
    assert_eq!(parse("3,4")?, (3, 4));
    assert_eq!(parse("-1,0")?, (-1, 0));
    assert!(parse("3").is_err());
    assert!(parse("3,x").is_err());
    assert!(parse("x,3").is_err());
    Ok(())
}

// 7. Check a function that should sort a list. Hand it several lists: what
// about an empty one, repeated numbers, or negative ones? (Lesson 181)
fn check_sort(sort: fn(&mut Vec<i32>)) {
    let cases = [
        (vec![], vec![]),
        (vec![3, 1, 2], vec![1, 2, 3]),
        (vec![2, 1, 2, 1], vec![1, 1, 2, 2]),
        (vec![0, -5, 5, -1], vec![-5, -1, 0, 5]),
    ];
    for (mut input, expected) in cases {
        sort(&mut input);
        assert_eq!(input, expected);
    }
}

// 8. Check a stack. The test hands you an empty one. Make sure that it gives
// things back in the right order, knows its length, and answers None when
// empty. (Lesson 181)
trait Stack {
    fn push(&mut self, n: i32);
    fn pop(&mut self) -> Option<i32>;
    fn len(&self) -> usize;
}

fn check_stack(stack: &mut dyn Stack) {
    assert_eq!(stack.len(), 0);
    assert_eq!(stack.pop(), None);
    stack.push(1);
    stack.push(2);
    assert_eq!(stack.len(), 2);
    assert_eq!(stack.pop(), Some(2));
    assert_eq!(stack.len(), 1);
    assert_eq!(stack.pop(), Some(1));
    assert_eq!(stack.pop(), None);
    assert_eq!(stack.len(), 0);
}
