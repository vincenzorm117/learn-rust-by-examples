// 273: When JSON does not fit
//
// from_str checks the JSON against the type, and its error says what did not
// fit and where: a missing field, a wrong type, or broken JSON, with the
// line and column. Some rules to know:
//
// - a missing Option field becomes None, but any other missing field is an
//   error
// - fields in the JSON that the type does not have are ignored, unless the
//   type says #[serde(deny_unknown_fields)]
// - numbers must fit: 300 is not a u8
//
// Run: ./run 273

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[allow(dead_code)] // the fields are only printed
struct Point {
    x: i32,
    y: i32,
    label: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct Strict {
    level: u8,
}

fn try_parse<'a, T: Deserialize<'a> + std::fmt::Debug>(json: &'a str) {
    match serde_json::from_str::<T>(json) {
        Ok(value) => println!("ok:    {value:?}"),
        Err(error) => println!("error: {error} [{:?}]", error.classify()),
    }
}

fn main() {
    try_parse::<Point>(r#"{"x": 1, "y": 2}"#);
    try_parse::<Point>(r#"{"x": 1, "y": 2, "label": "home", "colour": "red"}"#);
    try_parse::<Point>(r#"{"x": 1}"#);
    try_parse::<Point>(r#"{"x": 1, "y": "two"}"#);
    try_parse::<Point>(r#"{"x": 1.5, "y": 2}"#);
    try_parse::<Point>("{\n  \"x\": 1,\n  \"y\": 2,\n}"); // a trailing comma
    try_parse::<Strict>(r#"{"level": 3, "extra": true}"#);
    try_parse::<Strict>(r#"{"level": 300}"#);

    // The error has the position as numbers, too.
    let error = serde_json::from_str::<Point>("{\n\n  \"x\": oops }").unwrap_err();
    println!("line {}, column {}", error.line(), error.column());
}

// TRY IT: make `y` default to 0 when it is missing. Lesson 274 shows how,
// but try #[serde(default)] on the field first.
