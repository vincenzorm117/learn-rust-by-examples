// Quiz 14: Closures (lessons 150-156)
//
// Replace each todo!() with your own code, then run: ./quiz 14
// Check just one challenge, such as number 3: ./quiz 14 3
// Worked answers: quiz_answers.rs, next to this file

#![allow(unused)]

// 1. Store a closure in `triple` that multiplies its argument by 3. (Lesson
// 150)
fn use_closure(n: i32) -> i32 {
    let triple = |x: i32| -> i32 { todo!() };
    triple(n)
}

// 2. Store a closure in `clean` that trims a &str and turns it into an upper
// case String. (Lesson 150)
fn use_clean(text: &str) -> String {
    let clean = |s: &str| -> String { todo!() };
    clean(text)
}

// 3. Store a closure in `with_tax` that uses `percent` from outside: with 20
// percent, 100 becomes 120. (Lesson 151)
fn add_tax(price: u32, percent: u32) -> u32 {
    let with_tax = |p: u32| -> u32 { todo!() };
    with_tax(price)
}

// 4. Write a closure that adds its argument to `total`, and call it with 1, 2
// and 3. (Lesson 151)
fn closure_total() -> i32 {
    let mut total = 0;
    todo!();
    total
}

// 5. Call the function on n, then call it again on the result. (Lesson 153)
fn apply_twice(f: impl Fn(i32) -> i32, n: i32) -> i32 {
    todo!()
}

// 6. Answer with the numbers for which the test gives true. (Lesson 153)
fn keep_if(numbers: &[i32], test: impl Fn(i32) -> bool) -> Vec<i32> {
    todo!()
}

// 7. Call the action once with each number from 1 to n. (Lesson 154)
fn for_each_up_to(n: u32, mut action: impl FnMut(u32)) {
    todo!()
}

// 8. Use `for_each_up_to`, from the challenge above, to build text like
// "1,2,3,". (Lesson 154)
fn comma_list(n: u32) -> String {
    let mut text = String::new();
    todo!();
    text
}

// 9. Answer with the value if there is one, and otherwise with what the
// closure makes. The closure must not run when it is not needed. (Lesson 155)
fn value_or_make<T>(value: Option<T>, make: impl FnOnce() -> T) -> T {
    todo!()
}

// 10. Answer with a closure that adds `amount` to its argument. (Lesson 156)
fn make_adder(amount: i32) -> impl Fn(i32) -> i32 {
    |n| todo!()
}

// 11. Answer with a closure that counts: the first call gives 1, the next 2,
// and so on. (Lesson 156)
fn make_counter() -> impl FnMut() -> u32 {
    || todo!()
}

// 12. Combine two functions into one that calls f first and then g on the
// result. (Lesson 156)
fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    |x| todo!()
}

// 13. Answer with the operation for "+", "-" or "*", or None for anything
// else. (Lesson 156)
fn operation(symbol: char) -> Option<Box<dyn Fn(i32, i32) -> i32>> {
    todo!()
}

// 14. A pipeline keeps a list of steps. `run` sends the number through them in
// the order they were added. (Lesson 156)
struct Pipeline {
    steps: Vec<Box<dyn Fn(i32) -> i32>>,
}

impl Pipeline {
    fn new() -> Self {
        todo!()
    }

    /// Takes self and gives it back, so that calls can be chained.
    fn step(mut self, f: impl Fn(i32) -> i32 + 'static) -> Self {
        todo!()
    }

    fn run(&self, start: i32) -> i32 {
        todo!()
    }
}

// 15. Call the action until it gives Ok, but at most `attempts` times (at
// least 1). It receives the number of the attempt, starting from 1. Answer
// with the first Ok, or with the last error. (Lesson 154)
fn retry<T>(
    attempts: u32,
    mut action: impl FnMut(u32) -> Result<T, String>,
) -> Result<T, String> {
    todo!()
}

// 16. A cache remembers results, so that each input is computed only once. The
// function is stored in a field, and calling it looks like this:
// (self.compute)(n) (Lesson 151)
use std::collections::HashMap;

struct Cache<F: Fn(u64) -> u64> {
    compute: F,
    known: HashMap<u64, u64>,
}

impl<F: Fn(u64) -> u64> Cache<F> {
    fn new(compute: F) -> Self {
        todo!()
    }

    fn get(&mut self, n: u64) -> u64 {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_use_closure() {
    assert_eq!(use_closure(5), 15);
}

#[test]
fn c02_use_clean() {
    assert_eq!(use_clean(" hi "), "HI");
}

#[test]
fn c03_add_tax() {
    assert_eq!(add_tax(100, 20), 120);
    assert_eq!(add_tax(50, 0), 50);
}

#[test]
fn c04_closure_total() {
    assert_eq!(closure_total(), 6);
}

#[test]
fn c05_apply_twice() {
    assert_eq!(apply_twice(|n| n * 3, 2), 18);
    let step = 5;
    assert_eq!(apply_twice(|n| n + step, 0), 10);
}

#[test]
fn c06_keep_if() {
    let limit = 3;
    assert_eq!(keep_if(&[1, 5, 9], |n| n > limit), [5, 9]);
    assert_eq!(keep_if(&[1, 5, 9], |_| false), []);
}

#[test]
fn c07_for_each_up_to() {
    let mut seen = Vec::new();
    for_each_up_to(3, |i| seen.push(i));
    assert_eq!(seen, [1, 2, 3]);
}

#[test]
fn c08_comma_list() {
    assert_eq!(comma_list(3), "1,2,3,");
}

#[test]
fn c09_value_or_make() {
    assert_eq!(value_or_make(Some(1), || panic!("not needed")), 1);
    let name = String::from("made");
    assert_eq!(value_or_make(None, move || name), "made");
}

#[test]
fn c10_make_adder() {
    let add_ten = make_adder(10);
    assert_eq!(add_ten(5), 15);
    assert_eq!(make_adder(-1)(0), -1);
}

#[test]
fn c11_make_counter() {
    let mut a = make_counter();
    let mut b = make_counter();
    assert_eq!((a(), a(), a()), (1, 2, 3));
    assert_eq!(b(), 1);
}

#[test]
fn c12_compose() {
    let shout = compose(|s: &str| s.to_uppercase(), |s: String| s + "!");
    assert_eq!(shout("hey"), "HEY!");
}

#[test]
fn c13_operation() {
    assert_eq!(operation('+').unwrap()(2, 3), 5);
    assert_eq!(operation('-').unwrap()(2, 3), -1);
    assert_eq!(operation('*').unwrap()(2, 3), 6);
    assert!(operation('?').is_none());
}

#[test]
fn c14_pipeline() {
    let offset = 100;
    let pipeline = Pipeline::new().step(|n| n * 2).step(move |n| n + offset);
    assert_eq!(pipeline.run(5), 110);
    assert_eq!(pipeline.run(0), 100);
    assert_eq!(Pipeline::new().run(7), 7);
}

#[test]
fn c15_retry() {
    let mut calls = 0;
    let result = retry(5, |n| {
        calls += 1;
        if n < 3 { Err(format!("failed {n}")) } else { Ok(n * 10) }
    });
    assert_eq!(result, Ok(30));
    assert_eq!(calls, 3);
    assert_eq!(retry(2, |n| -> Result<(), String> { Err(format!("failed {n}")) }), Err(String::from("failed 2")));
}

#[test]
fn c16_cache() {
    let calls = std::cell::Cell::new(0); // a counter that closures can share
    let mut cache = Cache::new(|n| {
        calls.set(calls.get() + 1);
        n * n
    });
    assert_eq!((cache.get(4), cache.get(4), cache.get(5)), (16, 16, 25));
    assert_eq!(calls.get(), 2);
}
