// Quiz 2: Variables (lessons 009-016)
//
// Replace each todo!() with your own code, then run: ./quiz 2
// Check just one challenge, such as number 3: ./quiz 2 3
// Worked answers: quiz_answers.rs, next to this file
//
// Each challenge is a function, which lessons 030 to 032 explain. The last
// line of a function, written without a semicolon, is its answer. The type
// after the arrow says what kind of value that must be.
//
// Some challenges also ask you to change another line, and a few use a wrong
// value in place of todo!().

#![allow(unused)]

// 1. Give `apples` the value 5. (Lesson 009)
fn five_apples() -> i32 {
    let apples = todo!();
    apples
}

// 2. Create a variable called `age` with the value 30 in place of todo!(), and
// make the last line `age`. (Lesson 009)
fn make_age() -> i32 {
    todo!()
}

// 3. Create two variables, 6 and 7, and answer with their product. (Lesson
// 009)
fn product() -> i32 {
    todo!()
}

// 4. `total` is declared without a value. Give it one: price plus shipping.
// (Lesson 009)
fn late_value(price: i32, shipping: i32) -> i32 {
    let total;
    total = todo!();
    total
}

// 5. `score` cannot change. Put a value one higher into a new variable
// instead, and answer with that. (Lesson 010)
fn one_higher(score: i32) -> i32 {
    todo!()
}

// 6. Replace todo!() with a line that adds 4 to `total`. You will need to
// change the `let` line too. (Lesson 011)
fn add_four() -> i32 {
    let total = 1;
    todo!();
    total
}

// 7. Double `n` twice by changing the same variable, not by creating new ones.
// (Lesson 011)
fn double_twice(start: i32) -> i32 {
    let n = start;
    todo!();
    n
}

// 8. Change `lives` from 3 to 0 by assigning a new value, then answer with it.
// (Lesson 011)
fn game_over() -> i32 {
    todo!()
}

// 9. Shadow `x` with a new `x` that is 10 larger. (Lesson 012)
fn shadow_add(x: i32) -> i32 {
    let x = todo!();
    x
}

// 10. Shadow `text` twice: first with the spaces trimmed off, then with its
// length. (Lesson 012)
fn trimmed_length(text: &str) -> usize {
    todo!()
}

// 11. The inner block shadows `x`. What is `x` on the last line? Replace
// todo!() with the number, without using x. (Lesson 012)
fn outer_value() -> bool {
    let x = 5;
    {
        let x = x * 100;
    }
    let guess: i32 = todo!();
    x == guess
}

// 12. Create a variable `big` with the written type i64 and the value
// 5000000000. Answer with it. (Lesson 013)
fn big_number() -> i64 {
    todo!()
}

// 13. Parse the text as an i32 and answer with the number plus one. Write the
// type on a variable. (Lesson 013)
fn parse_and_add(text: &str) -> i32 {
    todo!()
}

// 14. Create `half` with a written type of f64 and the value one half. (Lesson
// 013)
fn one_half() -> f64 {
    todo!()
}

// 15. Give the constant its correct value, as a multiplication. (Lesson 014)
const MINUTES_PER_DAY: u32 = 0;
fn minutes_per_day() -> u32 {
    MINUTES_PER_DAY
}

// 16. Define MINUTES_PER_WEEK using MINUTES_PER_DAY from the challenge above.
// (Lesson 014)
const MINUTES_PER_WEEK: u32 = 0;
fn minutes_per_week() -> u32 {
    MINUTES_PER_WEEK
}

// 17. Create a constant MAX_SPEED of type u32 with the value 120 inside the
// function, and answer with the smaller of `speed` and MAX_SPEED. Numbers have
// a min method: a.min(b) (Lesson 014)
fn limit_speed(speed: u32) -> u32 {
    todo!()
}

// 18. Change the static so that it holds the text "welcome". (Lesson 015)
static GREETING: &str = "";
fn greeting() -> &'static str {
    GREETING
}

// 19. Unpack only the middle number of the three. Use _ for the two that you
// do not need. (Lesson 016)
fn middle(numbers: (i32, i32, i32)) -> i32 {
    todo!()
}

// 20. Everything together: parse the text into a mutable number, add 1 to it,
// then shadow it with its double, and answer with that. (Lesson 012)
fn all_together(text: &str) -> i32 {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_five_apples() {
    assert_eq!(five_apples(), 5);
}

#[test]
fn c02_make_age() {
    assert_eq!(make_age(), 30);
}

#[test]
fn c03_product() {
    assert_eq!(product(), 42);
}

#[test]
fn c04_late_value() {
    assert_eq!(late_value(10, 3), 13);
    assert_eq!(late_value(0, 5), 5);
}

#[test]
fn c05_one_higher() {
    assert_eq!(one_higher(10), 11);
}

#[test]
fn c06_add_four() {
    assert_eq!(add_four(), 5);
}

#[test]
fn c07_double_twice() {
    assert_eq!(double_twice(3), 12);
    assert_eq!(double_twice(-1), -4);
}

#[test]
fn c08_game_over() {
    assert_eq!(game_over(), 0);
}

#[test]
fn c09_shadow_add() {
    assert_eq!(shadow_add(1), 11);
}

#[test]
fn c10_trimmed_length() {
    assert_eq!(trimmed_length("  hello "), 5);
    assert_eq!(trimmed_length("a b"), 3);
}

#[test]
fn c11_outer_value() {
    assert_eq!(outer_value(), true);
}

#[test]
fn c12_big_number() {
    assert_eq!(big_number(), 5_000_000_000_i64);
}

#[test]
fn c13_parse_and_add() {
    assert_eq!(parse_and_add("41"), 42);
    assert_eq!(parse_and_add("-1"), 0);
}

#[test]
fn c14_one_half() {
    assert_eq!(one_half(), 0.5);
}

#[test]
fn c15_minutes_per_day() {
    assert_eq!(minutes_per_day(), 1440);
}

#[test]
fn c16_minutes_per_week() {
    assert_eq!(minutes_per_week(), 10080);
}

#[test]
fn c17_limit_speed() {
    assert_eq!(limit_speed(90), 90);
    assert_eq!(limit_speed(200), 120);
}

#[test]
fn c18_greeting() {
    assert_eq!(greeting(), "welcome");
}

#[test]
fn c19_middle() {
    assert_eq!(middle((1, 2, 3)), 2);
    assert_eq!(middle((7, 9, 8)), 9);
}

#[test]
fn c20_all_together() {
    assert_eq!(all_together("4"), 10);
    assert_eq!(all_together("-1"), 0);
}
