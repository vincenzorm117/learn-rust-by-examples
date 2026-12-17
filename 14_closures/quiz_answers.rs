// Worked answers for quiz 14: Closures
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Store a closure in `triple` that multiplies its argument by 3. (Lesson
// 150)
fn use_closure(n: i32) -> i32 {
    let triple = |x: i32| x * 3;
    triple(n)
}

// 2. Store a closure in `clean` that trims a &str and turns it into an upper
// case String. (Lesson 150)
fn use_clean(text: &str) -> String {
    let clean = |s: &str| s.trim().to_uppercase();
    clean(text)
}

// 3. Store a closure in `with_tax` that uses `percent` from outside: with 20
// percent, 100 becomes 120. (Lesson 151)
fn add_tax(price: u32, percent: u32) -> u32 {
    let with_tax = |p: u32| p + p * percent / 100;
    with_tax(price)
}

// 4. Write a closure that adds its argument to `total`, and call it with 1, 2
// and 3. (Lesson 151)
fn closure_total() -> i32 {
    let mut total = 0;
    let mut add = |n: i32| total += n;
    add(1);
    add(2);
    add(3);
    total
}

// 5. Call the function on n, then call it again on the result. (Lesson 153)
fn apply_twice(f: impl Fn(i32) -> i32, n: i32) -> i32 {
    f(f(n))
}

// 6. Answer with the numbers for which the test gives true. (Lesson 153)
fn keep_if(numbers: &[i32], test: impl Fn(i32) -> bool) -> Vec<i32> {
    let mut result = Vec::new();
    for &n in numbers {
        if test(n) {
            result.push(n);
        }
    }
    result
}

// 7. Call the action once with each number from 1 to n. (Lesson 154)
fn for_each_up_to(n: u32, mut action: impl FnMut(u32)) {
    for i in 1..=n {
        action(i);
    }
}

// 8. Use `for_each_up_to`, from the challenge above, to build text like
// "1,2,3,". (Lesson 154)
fn comma_list(n: u32) -> String {
    let mut text = String::new();
    for_each_up_to(n, |i| text.push_str(&format!("{i},")));
    text
}

// 9. Answer with the value if there is one, and otherwise with what the
// closure makes. The closure must not run when it is not needed. (Lesson 155)
fn value_or_make<T>(value: Option<T>, make: impl FnOnce() -> T) -> T {
    match value {
        Some(value) => value,
        None => make(),
    }
}

// 10. Answer with a closure that adds `amount` to its argument. (Lesson 156)
fn make_adder(amount: i32) -> impl Fn(i32) -> i32 {
    move |n| n + amount
}

// 11. Answer with a closure that counts: the first call gives 1, the next 2,
// and so on. (Lesson 156)
fn make_counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}

// 12. Combine two functions into one that calls f first and then g on the
// result. (Lesson 156)
fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    move |x| g(f(x))
}

// 13. Answer with the operation for "+", "-" or "*", or None for anything
// else. (Lesson 156)
fn operation(symbol: char) -> Option<Box<dyn Fn(i32, i32) -> i32>> {
    match symbol {
        '+' => Some(Box::new(|a, b| a + b)),
        '-' => Some(Box::new(|a, b| a - b)),
        '*' => Some(Box::new(|a, b| a * b)),
        _ => None,
    }
}

// 14. A pipeline keeps a list of steps. `run` sends the number through them in
// the order they were added. (Lesson 156)
struct Pipeline {
    steps: Vec<Box<dyn Fn(i32) -> i32>>,
}

impl Pipeline {
    fn new() -> Self {
        Pipeline { steps: Vec::new() }
    }

    /// Takes self and gives it back, so that calls can be chained.
    fn step(mut self, f: impl Fn(i32) -> i32 + 'static) -> Self {
        self.steps.push(Box::new(f));
        self
    }

    fn run(&self, start: i32) -> i32 {
        let mut value = start;
        for step in &self.steps {
            value = step(value);
        }
        value
    }
}

// 15. Call the action until it gives Ok, but at most `attempts` times (at
// least 1). It receives the number of the attempt, starting from 1. Answer
// with the first Ok, or with the last error. (Lesson 154)
fn retry<T>(
    attempts: u32,
    mut action: impl FnMut(u32) -> Result<T, String>,
) -> Result<T, String> {
    let mut attempt = 1;
    loop {
        let result = action(attempt);
        if result.is_ok() || attempt >= attempts {
            return result;
        }
        attempt += 1;
    }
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
        Cache { compute, known: HashMap::new() }
    }

    fn get(&mut self, n: u64) -> u64 {
        if let Some(&result) = self.known.get(&n) {
            return result;
        }
        let result = (self.compute)(n);
        self.known.insert(n, result);
        result
    }
}
