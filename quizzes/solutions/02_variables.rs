// Worked answers for quiz 2: Variables
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Give `apples` the value 5. (Lesson 009)
fn five_apples() -> i32 {
    let apples = 5;
    apples
}

// 2. Create a variable called `age` with the value 30 in place of todo!(), and
// make the last line `age`. (Lesson 009)
fn make_age() -> i32 {
    let age = 30;
    age
}

// 3. Create two variables, 6 and 7, and answer with their product. (Lesson
// 009)
fn product() -> i32 {
    let a = 6;
    let b = 7;
    a * b
}

// 4. `total` is declared without a value. Give it one: price plus shipping.
// (Lesson 009)
fn late_value(price: i32, shipping: i32) -> i32 {
    let total;
    total = price + shipping;
    total
}

// 5. `score` cannot change. Put a value one higher into a new variable
// instead, and answer with that. (Lesson 010)
fn one_higher(score: i32) -> i32 {
    let new_score = score + 1;
    new_score
}

// 6. Replace todo!() with a line that adds 4 to `total`. You will need to
// change the `let` line too. (Lesson 011)
fn add_four() -> i32 {
    let mut total = 1;
    total += 4;
    total
}

// 7. Double `n` twice by changing the same variable, not by creating new ones.
// (Lesson 011)
fn double_twice(start: i32) -> i32 {
    let mut n = start;
    n *= 2;
    n *= 2;
    n
}

// 8. Change `lives` from 3 to 0 by assigning a new value, then answer with it.
// (Lesson 011)
fn game_over() -> i32 {
    let mut lives = 3;
    lives = 0;
    lives
}

// 9. Shadow `x` with a new `x` that is 10 larger. (Lesson 012)
fn shadow_add(x: i32) -> i32 {
    let x = x + 10;
    x
}

// 10. Shadow `text` twice: first with the spaces trimmed off, then with its
// length. (Lesson 012)
fn trimmed_length(text: &str) -> usize {
    let text = text.trim();
    let text = text.len();
    text
}

// 11. The inner block shadows `x`. What is `x` on the last line? Replace
// todo!() with the number, without using x. (Lesson 012)
fn outer_value() -> bool {
    let x = 5;
    {
        let x = x * 100;
    }
    let guess: i32 = 5;
    x == guess
}

// 12. Create a variable `big` with the written type i64 and the value
// 5000000000. Answer with it. (Lesson 013)
fn big_number() -> i64 {
    let big: i64 = 5_000_000_000;
    big
}

// 13. Parse the text as an i32 and answer with the number plus one. Write the
// type on a variable. (Lesson 013)
fn parse_and_add(text: &str) -> i32 {
    let n: i32 = text.parse().unwrap();
    n + 1
}

// 14. Create `half` with a written type of f64 and the value one half. (Lesson
// 013)
fn one_half() -> f64 {
    let half: f64 = 0.5;
    half
}

// 15. Give the constant its correct value, as a multiplication. (Lesson 014)
const MINUTES_PER_DAY: u32 = 24 * 60;
fn minutes_per_day() -> u32 {
    MINUTES_PER_DAY
}

// 16. Define MINUTES_PER_WEEK using MINUTES_PER_DAY from the challenge above.
// (Lesson 014)
const MINUTES_PER_WEEK: u32 = MINUTES_PER_DAY * 7;
fn minutes_per_week() -> u32 {
    MINUTES_PER_WEEK
}

// 17. Create a constant MAX_SPEED of type u32 with the value 120 inside the
// function, and answer with the smaller of `speed` and MAX_SPEED. Numbers have
// a min method: a.min(b) (Lesson 014)
fn limit_speed(speed: u32) -> u32 {
    const MAX_SPEED: u32 = 120;
    speed.min(MAX_SPEED)
}

// 18. Change the static so that it holds the text "welcome". (Lesson 015)
static GREETING: &str = "welcome";
fn greeting() -> &'static str {
    GREETING
}

// 19. Unpack only the middle number of the three. Use _ for the two that you
// do not need. (Lesson 016)
fn middle(numbers: (i32, i32, i32)) -> i32 {
    let (_, wanted, _) = numbers;
    wanted
}

// 20. Everything together: parse the text into a mutable number, add 1 to it,
// then shadow it with its double, and answer with that. (Lesson 012)
fn all_together(text: &str) -> i32 {
    let mut n: i32 = text.parse().unwrap();
    n += 1;
    let n = n * 2;
    n
}
