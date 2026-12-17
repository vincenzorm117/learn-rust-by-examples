// Worked answers for quiz 10: Error handling
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Panic with the message "empty list" if the slice is empty. Otherwise
// answer with the first number. (Lesson 108)
fn first_or_panic(numbers: &[i32]) -> i32 {
    if numbers.is_empty() {
        panic!("empty list");
    }
    numbers[0]
}

// 2. Divide a by b, or give the error "division by zero". (Lesson 109)
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("division by zero"));
    }
    Ok(a / b)
}

// 3. Turn the outcome into text: "got 3" or "failed: reason". Use match.
// (Lesson 109)
fn report(outcome: Result<i32, String>) -> String {
    match outcome {
        Ok(value) => format!("got {value}"),
        Err(reason) => format!("failed: {reason}"),
    }
}

// 4. Parse the text as a number, using the fallback when that fails. (Lesson
// 109)
fn parse_or(text: &str, fallback: i32) -> i32 {
    text.parse().unwrap_or(fallback)
}

// 5. Parse the text, panicking with your own message "not a number" if it is
// not valid. (Lesson 110)
fn must_parse(text: &str) -> i32 {
    text.parse().expect("not a number")
}

// 6. Parse both texts and multiply the numbers. Pass any error on with ?.
// (Lesson 111)
use std::num::ParseIntError;

fn multiply(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let a: i32 = a.parse()?;
    let b: i32 = b.parse()?;
    Ok(a * b)
}

// 7. Call `divide` twice: divide a by b, then that result by c. (Lesson 111)
fn divide_twice(a: i32, b: i32, c: i32) -> Result<i32, String> {
    let first = divide(a, b)?;
    divide(first, c)
}

// 8. Add up numbers separated by commas, such as "1, 2, 3". Stop at the first
// one that is not valid. (Lesson 111)
fn sum_list(text: &str) -> Result<i32, ParseIntError> {
    let mut sum = 0;
    for part in text.split(',') {
        let n: i32 = part.trim().parse()?;
        sum += n;
    }
    Ok(sum)
}

// 9. Answer with the second word's first letter. Use ? on the Options. (Lesson
// 113)
fn second_initial(text: &str) -> Option<char> {
    let word = text.split_whitespace().nth(1)?;
    word.chars().next()
}

// 10. Turn the Option into a Result, with the error "no name". (Lesson 114)
fn require_name(name: Option<&str>) -> Result<&str, String> {
    name.ok_or(String::from("no name"))
}

// 11. Parse the port, replacing the standard error by text like "bad port:
// abc". (Lesson 114)
fn parse_port(text: &str) -> Result<u16, String> {
    text.parse().map_err(|_| format!("bad port: {text}"))
}

// 12. Check an age. Below 0 is TooLow, and above 150 is TooHigh with the
// amount by which it is over. (Lesson 115)
#[derive(Debug, PartialEq)]
enum AgeError {
    TooLow,
    TooHigh { over: i32 },
}

fn check_age(age: i32) -> Result<i32, AgeError> {
    if age < 0 {
        Err(AgeError::TooLow)
    } else if age > 150 {
        Err(AgeError::TooHigh { over: age - 150 })
    } else {
        Ok(age)
    }
}

// 13. React to each kind of error: use 0 when the age is too low, and 150 when
// it is too high. (Lesson 115)
fn repaired_age(age: i32) -> i32 {
    match check_age(age) {
        Ok(age) => age,
        Err(AgeError::TooLow) => 0,
        Err(AgeError::TooHigh { .. }) => 150,
    }
}

// 14. Fill in the two conversions. Then use ? on both the parsing and the age
// check. (Lesson 116)
#[derive(Debug, PartialEq)]
enum FormError {
    NotANumber(ParseIntError),
    BadAge(AgeError),
}

impl From<ParseIntError> for FormError {
    fn from(error: ParseIntError) -> Self {
        FormError::NotANumber(error)
    }
}

impl From<AgeError> for FormError {
    fn from(error: AgeError) -> Self {
        FormError::BadAge(error)
    }
}

fn read_age(text: &str) -> Result<i32, FormError> {
    let age: i32 = text.parse()?;
    let age = check_age(age)?;
    Ok(age)
}

// 15. Parse "WIDTHxHEIGHT", such as "3x4.5", into a whole number and a float,
// and multiply them. Give the text "missing x" as the error if there is no x,
// and pass the others on. (Lesson 117)
use std::error::Error;

fn parse_area(text: &str) -> Result<f64, Box<dyn Error>> {
    let (width, height) = text.split_once('x').ok_or("missing x")?;
    let width: u32 = width.parse()?;
    let height: f64 = height.parse()?;
    Ok(width as f64 * height)
}

// 16. Parse every part, giving either all numbers or the first error. (Lesson
// 118)
fn parse_all(parts: &[&str]) -> Result<Vec<i32>, ParseIntError> {
    parts.iter().map(|part| part.parse()).collect()
}

// 17. Separate the good from the bad: answer with the numbers, and with the
// texts that could not be parsed. (Lesson 118)
fn separate(parts: &[&str]) -> (Vec<i32>, Vec<String>) {
    let mut good = Vec::new();
    let mut bad = Vec::new();
    for part in parts {
        match part.parse() {
            Ok(n) => good.push(n),
            Err(_) => bad.push(part.to_string()),
        }
    }
    (good, bad)
}

// 18. Parse a line like "port = 80" into its name and number. The errors are
// "missing =", "missing name" and "bad number: ...", with the text in
// question. (Lesson 114)
fn parse_setting(line: &str) -> Result<(String, i32), String> {
    let (name, value) = line.split_once('=').ok_or("missing =")?;
    let (name, value) = (name.trim(), value.trim());
    if name.is_empty() {
        return Err(String::from("missing name"));
    }
    let number = value.parse().map_err(|_| format!("bad number: {value}"))?;
    Ok((name.to_string(), number))
}

// 19. Parse several settings, one per line, skipping empty lines. Put the line
// number, starting from 1, in front of any error: "line 2: missing =". Call
// `parse_setting`. (Lesson 111)
fn parse_settings(text: &str) -> Result<Vec<(String, i32)>, String> {
    let mut settings = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let setting = parse_setting(line).map_err(|error| format!("line {}: {error}", i + 1))?;
        settings.push(setting);
    }
    Ok(settings)
}

// 20. Evaluate text in which operators follow their numbers: "3 4 + 2 *" means
// (3 + 4) * 2. Push numbers on a stack. An operator (+, - or *) takes two off
// and pushes the result. Exactly one number must be left. (Lesson 115)
#[derive(Debug, PartialEq)]
enum StackError {
    NotEnoughNumbers,
    UnknownWord(String),
    NumbersLeftOver,
}

fn evaluate(text: &str) -> Result<i32, StackError> {
    let mut stack: Vec<i32> = Vec::new();
    for word in text.split_whitespace() {
        if let Ok(n) = word.parse() {
            stack.push(n);
            continue;
        }
        if !matches!(word, "+" | "-" | "*") {
            return Err(StackError::UnknownWord(word.to_string()));
        }
        let b = stack.pop().ok_or(StackError::NotEnoughNumbers)?;
        let a = stack.pop().ok_or(StackError::NotEnoughNumbers)?;
        stack.push(match word {
            "+" => a + b,
            "-" => a - b,
            _ => a * b,
        });
    }
    let result = stack.pop().ok_or(StackError::NotEnoughNumbers)?;
    if stack.is_empty() { Ok(result) } else { Err(StackError::NumbersLeftOver) }
}
