// Quiz 17: Testing (lessons 180-183)
//
// Replace each todo!() with your own code, then run: ./quiz 17
// Check just one challenge, such as number 3: ./quiz 17 3
// Worked answers: quiz_answers.rs, next to this file
//
// This quiz is the other way round: you write the checks. Each function
// receives some code to check, as a parameter. Use assert! and assert_eq! on
// it, just as in a #[test] function.
//
// Your checks must pass for correct code, and must panic for every broken
// version that the tests below try. Think about which mistakes are likely, and
// try to resist looking at them first.

#![allow(unused)]

/// Does this check panic?
fn catches(check: impl FnOnce() + std::panic::UnwindSafe) -> bool {
    std::panic::catch_unwind(check).is_err()
}

// 1. Check a function that should answer with the larger of two numbers.
// (Lesson 180)
fn check_max(max: fn(i32, i32) -> i32) {
    todo!()
}

// 2. Check a function that should tell whether a year is a leap year:
// divisible by 4, except for centuries, which must be divisible by 400.
// (Lesson 180)
fn check_leap_year(is_leap: fn(u32) -> bool) {
    todo!()
}

// 3. Check a function that should cut a text down to at most `limit`
// characters (not bytes), and leave shorter texts alone. (Lesson 181)
fn check_truncate(truncate: fn(&str, usize) -> String) {
    todo!()
}

// 4. Check a function that should compute an average as an f64. Remember that
// floats need a tolerance: the correct version may be off by a tiny amount.
// (Lesson 181)
fn check_average(average: fn(&[f64]) -> f64) {
    todo!()
}

// 5. Check that a function panics when the divisor is 0, and works normally
// otherwise. Since this is not a #[test], use `catches` from the top of this
// file in place of #[should_panic]. (Lesson 182)
fn check_divide_panics(divide: fn(i32, i32) -> i32) {
    todo!()
}

// 6. Check a parser for text like "3,4". Use ? on the calls that should work,
// and is_err for those that should not. (Lesson 183)
type Pair = Result<(i32, i32), String>;

fn check_parse_pair(parse: fn(&str) -> Pair) -> Result<(), String> {
    todo!()
}

// 7. Check a function that should sort a list. Hand it several lists: what
// about an empty one, repeated numbers, or negative ones? (Lesson 181)
fn check_sort(sort: fn(&mut Vec<i32>)) {
    todo!()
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
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_check_max() {
    check_max(|a, b| a.max(b)); // correct code must pass
    assert!(catches(|| check_max(|a, _| a)), "missed: always answers with the first");
    assert!(catches(|| check_max(|_, b| b)), "missed: always answers with the second");
    assert!(catches(|| check_max(|a, b| a.min(b))), "missed: answers with the smaller one");
    assert!(catches(|| check_max(|a, b| a.max(b).max(0))), "missed: wrong for negative numbers");
}

#[test]
fn c02_check_leap_year() {
    check_leap_year(|y| y % 4 == 0 && y % 100 != 0 || y % 400 == 0);
    assert!(catches(|| check_leap_year(|y| y % 4 == 0)), "missed: 1900 counted as a leap year");
    assert!(catches(|| check_leap_year(|y| y % 4 == 0 && y % 100 != 0)), "missed: 2000 not counted");
    assert!(catches(|| check_leap_year(|y| y % 400 == 0)), "missed: 2024 not counted");
    assert!(catches(|| check_leap_year(|_| true)), "missed: every year counted");
}

#[test]
fn c03_check_truncate() {
    check_truncate(|text, limit| text.chars().take(limit).collect());
    assert!(catches(|| check_truncate(|text, limit| text[..limit].to_string())), "missed: panics for short texts");
    assert!(catches(|| check_truncate(|text, _| text.to_string())), "missed: never cuts anything");
    assert!(catches(|| check_truncate(|text, limit| text.chars().take(limit + 1).collect())), "missed: one too many");
    assert!(catches(|| check_truncate(|text, limit| text.bytes().take(limit).map(|b| b as char).collect())), "missed: counts bytes");
}

#[test]
fn c04_check_average() {
    check_average(|v| v.iter().sum::<f64>() / v.len() as f64);
    check_average(|v| v.iter().map(|x| x / v.len() as f64).sum());
    assert!(catches(|| check_average(|v| v.iter().sum())), "missed: forgets to divide");
    assert!(catches(|| check_average(|v| (v.iter().sum::<f64>() / v.len() as f64).floor())), "missed: drops the fraction");
    assert!(catches(|| check_average(|v| v[0])), "missed: answers with the first number");
}

#[test]
fn c05_check_divide_panics() {
    check_divide_panics(|a, b| a / b);
    assert!(catches(|| check_divide_panics(|a, b| a.checked_div(b).unwrap_or(0))), "missed: answers 0 instead of panicking");
    assert!(catches(|| check_divide_panics(|_, _| panic!("always"))), "missed: panics every time");
}

#[test]
fn c06_check_parse_pair() {
    fn correct(text: &str) -> Pair {
        let (a, b) = text.split_once(',').ok_or("no comma")?;
        let number = |s: &str| s.parse::<i32>().map_err(|e| e.to_string());
        Ok((number(a)?, number(b)?))
    }
    fn swapped(text: &str) -> Pair { correct(text).map(|(a, b)| (b, a)) }
    fn forgiving(text: &str) -> Pair { Ok(correct(text).unwrap_or((0, 0))) }
    fn refuses_all(_: &str) -> Pair { Err(String::from("no")) }
    let rejects = |parse: fn(&str) -> Pair| !matches!(std::panic::catch_unwind(|| check_parse_pair(parse)), Ok(Ok(())));
    assert_eq!(check_parse_pair(correct), Ok(()));
    assert!(rejects(swapped), "missed: the numbers are swapped");
    assert!(rejects(forgiving), "missed: accepts invalid text");
    assert!(rejects(refuses_all), "missed: refuses everything");
}

#[test]
fn c07_check_sort() {
    check_sort(|v| v.sort());
    assert!(catches(|| check_sort(|_| {})), "missed: does nothing");
    assert!(catches(|| check_sort(|v| v.reverse())), "missed: only reverses");
    assert!(catches(|| check_sort(|v| { v.sort(); v.dedup(); })), "missed: loses repeated numbers");
    assert!(catches(|| check_sort(|v| v.sort_by_key(|n| n.abs()))), "missed: ignores the minus sign");
    assert!(catches(|| check_sort(|v| { v.sort(); v[0]; })), "missed: panics for an empty list");
    assert!(catches(|| check_sort(|v| v.clear())), "missed: deletes everything");
}

#[test]
fn c08_push() {
    /// bug 0: correct, 1: queue order, 2: pop keeps the item, 3: len is stuck after pop
    struct Fake { items: Vec<i32>, pushed: usize, bug: u8 }
    impl Stack for Fake {
        fn push(&mut self, n: i32) { self.items.push(n); self.pushed += 1; }
        fn pop(&mut self) -> Option<i32> {
            match self.bug {
                1 if !self.items.is_empty() => Some(self.items.remove(0)),
                2 => self.items.last().copied(),
                _ => self.items.pop(),
            }
        }
        fn len(&self) -> usize { if self.bug == 3 { self.pushed } else { self.items.len() } }
    }
    let fake = |bug| Fake { items: Vec::new(), pushed: 0, bug };
    check_stack(&mut fake(0));
    assert!(catches(move || check_stack(&mut fake(1))), "missed: first in, first out");
    assert!(catches(move || check_stack(&mut fake(2))), "missed: pop does not remove anything");
    assert!(catches(move || check_stack(&mut fake(3))), "missed: len is wrong after pop");
}
