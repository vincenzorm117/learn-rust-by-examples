// Quiz 10: Error handling (lessons 108-118)
//
// Replace each todo!() with your own code, then run: ./quiz 10
// Check just one challenge, such as number 3: ./quiz 10 3
// Worked answers: quiz_answers.rs, next to this file

#![allow(unused)]

// 1. Panic with the message "empty list" if the slice is empty. Otherwise
// answer with the first number. (Lesson 108)
fn first_or_panic(numbers: &[i32]) -> i32 {
    todo!()
}

// 2. Divide a by b, or give the error "division by zero". (Lesson 109)
fn divide(a: i32, b: i32) -> Result<i32, String> {
    todo!()
}

// 3. Turn the outcome into text: "got 3" or "failed: reason". Use match.
// (Lesson 109)
fn report(outcome: Result<i32, String>) -> String {
    todo!()
}

// 4. Parse the text as a number, using the fallback when that fails. (Lesson
// 109)
fn parse_or(text: &str, fallback: i32) -> i32 {
    todo!()
}

// 5. Parse the text, panicking with your own message "not a number" if it is
// not valid. (Lesson 110)
fn must_parse(text: &str) -> i32 {
    todo!()
}

// 6. Parse both texts and multiply the numbers. Pass any error on with ?.
// (Lesson 111)
use std::num::ParseIntError;

fn multiply(a: &str, b: &str) -> Result<i32, ParseIntError> {
    todo!()
}

// 7. Call `divide` twice: divide a by b, then that result by c. (Lesson 111)
fn divide_twice(a: i32, b: i32, c: i32) -> Result<i32, String> {
    todo!()
}

// 8. Add up numbers separated by commas, such as "1, 2, 3". Stop at the first
// one that is not valid. (Lesson 111)
fn sum_list(text: &str) -> Result<i32, ParseIntError> {
    todo!()
}

// 9. Answer with the second word's first letter. Use ? on the Options. (Lesson
// 113)
fn second_initial(text: &str) -> Option<char> {
    todo!()
}

// 10. Turn the Option into a Result, with the error "no name". (Lesson 114)
fn require_name(name: Option<&str>) -> Result<&str, String> {
    todo!()
}

// 11. Parse the port, replacing the standard error by text like "bad port:
// abc". (Lesson 114)
fn parse_port(text: &str) -> Result<u16, String> {
    todo!()
}

// 12. Check an age. Below 0 is TooLow, and above 150 is TooHigh with the
// amount by which it is over. (Lesson 115)
#[derive(Debug, PartialEq)]
enum AgeError {
    TooLow,
    TooHigh { over: i32 },
}

fn check_age(age: i32) -> Result<i32, AgeError> {
    todo!()
}

// 13. React to each kind of error: use 0 when the age is too low, and 150 when
// it is too high. (Lesson 115)
fn repaired_age(age: i32) -> i32 {
    todo!()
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
        todo!()
    }
}

impl From<AgeError> for FormError {
    fn from(error: AgeError) -> Self {
        todo!()
    }
}

fn read_age(text: &str) -> Result<i32, FormError> {
    todo!()
}

// 15. Parse "WIDTHxHEIGHT", such as "3x4.5", into a whole number and a float,
// and multiply them. Give the text "missing x" as the error if there is no x,
// and pass the others on. (Lesson 117)
use std::error::Error;

fn parse_area(text: &str) -> Result<f64, Box<dyn Error>> {
    todo!()
}

// 16. Parse every part, giving either all numbers or the first error. (Lesson
// 118)
fn parse_all(parts: &[&str]) -> Result<Vec<i32>, ParseIntError> {
    todo!()
}

// 17. Separate the good from the bad: answer with the numbers, and with the
// texts that could not be parsed. (Lesson 118)
fn separate(parts: &[&str]) -> (Vec<i32>, Vec<String>) {
    todo!()
}

// 18. Parse a line like "port = 80" into its name and number. The errors are
// "missing =", "missing name" and "bad number: ...", with the text in
// question. (Lesson 114)
fn parse_setting(line: &str) -> Result<(String, i32), String> {
    todo!()
}

// 19. Parse several settings, one per line, skipping empty lines. Put the line
// number, starting from 1, in front of any error: "line 2: missing =". Call
// `parse_setting`. (Lesson 111)
fn parse_settings(text: &str) -> Result<Vec<(String, i32)>, String> {
    todo!()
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
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_first_or_panic() {
    assert_eq!(first_or_panic(&[5, 6]), 5);
    let panic = std::panic::catch_unwind(|| first_or_panic(&[])).unwrap_err();
    assert_eq!(panic.downcast_ref::<&str>(), Some(&"empty list"));
}

#[test]
fn c02_divide() {
    assert_eq!(divide(7, 2), Ok(3));
    assert_eq!(divide(7, 0), Err(String::from("division by zero")));
}

#[test]
fn c03_report() {
    assert_eq!(report(Ok(3)), "got 3");
    assert_eq!(report(Err(String::from("no luck"))), "failed: no luck");
}

#[test]
fn c04_parse_or() {
    assert_eq!(parse_or("12", 0), 12);
    assert_eq!(parse_or("x", -1), -1);
}

#[test]
fn c05_must_parse() {
    assert_eq!(must_parse("8"), 8);
    let panic = std::panic::catch_unwind(|| must_parse("x")).unwrap_err();
    let message = panic.downcast_ref::<String>().expect("expect() panics with a String");
    assert!(message.starts_with("not a number"), "the message was {message:?}");
}

#[test]
fn c06_multiply() {
    assert_eq!(multiply("6", "7"), Ok(42));
    assert!(multiply("6", "x").is_err());
    assert!(multiply("", "7").is_err());
}

#[test]
fn c07_divide_twice() {
    assert_eq!(divide_twice(100, 5, 2), Ok(10));
    assert!(divide_twice(100, 0, 2).is_err());
    assert!(divide_twice(100, 5, 0).is_err());
}

#[test]
fn c08_sum_list() {
    assert_eq!(sum_list("1, 2, 3"), Ok(6));
    assert!(sum_list("1, two").is_err());
}

#[test]
fn c09_second_initial() {
    assert_eq!(second_initial("Ada Lovelace"), Some('L'));
    assert_eq!(second_initial("Ada"), None);
}

#[test]
fn c10_require_name() {
    assert_eq!(require_name(Some("Ada")), Ok("Ada"));
    assert_eq!(require_name(None), Err(String::from("no name")));
}

#[test]
fn c11_parse_port() {
    assert_eq!(parse_port("80"), Ok(80));
    assert_eq!(parse_port("abc"), Err(String::from("bad port: abc")));
    assert_eq!(parse_port("70000"), Err(String::from("bad port: 70000")));
}

#[test]
fn c12_check_age() {
    assert_eq!(check_age(36), Ok(36));
    assert_eq!(check_age(-1), Err(AgeError::TooLow));
    assert_eq!(check_age(160), Err(AgeError::TooHigh { over: 10 }));
}

#[test]
fn c13_repaired_age() {
    assert_eq!(repaired_age(36), 36);
    assert_eq!(repaired_age(-9), 0);
    assert_eq!(repaired_age(999), 150);
}

#[test]
fn c14_from() {
    assert_eq!(read_age("40"), Ok(40));
    assert_eq!(read_age("-4"), Err(FormError::BadAge(AgeError::TooLow)));
    assert!(matches!(read_age("x"), Err(FormError::NotANumber(_))));
}

#[test]
fn c15_parse_area() {
    assert_eq!(parse_area("3x4.5").unwrap(), 13.5);
    assert_eq!(parse_area("34").unwrap_err().to_string(), "missing x");
    assert!(parse_area("ax4").unwrap_err().is::<ParseIntError>());
    assert!(parse_area("3xb").unwrap_err().is::<std::num::ParseFloatError>());
}

#[test]
fn c16_parse_all() {
    assert_eq!(parse_all(&["1", "2"]), Ok(vec![1, 2]));
    assert!(parse_all(&["1", "x", "3"]).is_err());
}

#[test]
fn c17_separate() {
    assert_eq!(separate(&["1", "x", "3", ""]), (vec![1, 3], vec![String::from("x"), String::new()]));
}

#[test]
fn c18_parse_setting() {
    assert_eq!(parse_setting("port = 80"), Ok((String::from("port"), 80)));
    assert_eq!(parse_setting("port"), Err(String::from("missing =")));
    assert_eq!(parse_setting(" = 80"), Err(String::from("missing name")));
    assert_eq!(parse_setting("port = many"), Err(String::from("bad number: many")));
}

#[test]
fn c19_parse_settings() {
    assert_eq!(parse_settings("a = 1\n\nb = 2"), Ok(vec![(String::from("a"), 1), (String::from("b"), 2)]));
    assert_eq!(parse_settings("a = 1\nb"), Err(String::from("line 2: missing =")));
}

#[test]
fn c20_evaluate() {
    assert_eq!(evaluate("3 4 + 2 *"), Ok(14));
    assert_eq!(evaluate("10 2 -"), Ok(8));
    assert_eq!(evaluate("1 +"), Err(StackError::NotEnoughNumbers));
    assert_eq!(evaluate(""), Err(StackError::NotEnoughNumbers));
    assert_eq!(evaluate("1 2"), Err(StackError::NumbersLeftOver));
    assert_eq!(evaluate("1 2 ^"), Err(StackError::UnknownWord(String::from("^"))));
}
