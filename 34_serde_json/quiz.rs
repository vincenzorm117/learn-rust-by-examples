// Quiz 34: serde and JSON (lessons 272-276)
//
// Replace each todo!() with your own code, then run: ./quiz 34
// Check just one challenge, such as number 3: ./quiz 34 3
// Worked answers: quiz_answers.rs, next to this file
//
// Challenges 1 to 4 have no todo!(): add #[serde(...)] attributes to the
// types until their tests pass. Until then they show up as FAILED, not todo.

#![allow(unused)]

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

// 1. Add attributes, so that in JSON the year is called "published", and
// missing tags mean an empty list. (Lessons 272 and 274)
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Book {
    title: String,
    year: u16,
    tags: Vec<String>,
}

// 2. Add attributes, so that a missing port means 8080, a missing `debug`
// means false, and a missing `name` is still an error. (Lessons 273 and 274)
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Settings {
    name: String,
    port: u16,
    debug: bool,
}

// 3. Add attributes, so that the JSON uses camelCase names, `password`
// never appears in it (and is empty after reading), and `nickname` is left
// out when it is None. (Lesson 274)
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct User {
    user_name: String,
    created_at: u64,
    password: String,
    nickname: Option<String>,
}

// 4. Add attributes for JSON like {"kind": "circle", "radius": 1.5} and
// {"kind": "rectangle", "width": 2.0, "height": 3.0}. (Lesson 275)
#[derive(Debug, PartialEq, Serialize, Deserialize)]
enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
}

// 5. Read an order such as {"items": [{"price": 2.5, "quantity": 2}, ...]}
// and answer the total of price times quantity. Answer None if the JSON is
// broken or something is missing. Use Value. (Lesson 276)
fn order_total(json: &str) -> Option<f64> {
    todo!()
}

// 6. Where JSON is broken: the line number of the error, or None if the
// text is valid JSON. (Lesson 273)
fn error_line(json: &str) -> Option<usize> {
    todo!()
}

// 7. Rename every object key `from` to `to`, also inside nested objects and
// arrays. (Lesson 276)
fn rename_keys(value: &mut Value, from: &str, to: &str) {
    todo!()
}

// 8. Apply a JSON Merge Patch (RFC 7386) to `target`: if the patch is an
// object, each of its keys replaces the same key in target, recursively for
// objects, and a null removes the key. A patch that is not an object
// replaces target completely. (Lesson 276)
fn merge_patch(target: &mut Value, patch: &Value) {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_book() {
    let book = Book { title: "Dune".into(), year: 1965, tags: vec!["sf".into(), "classic".into()] };
    let json = serde_json::to_string(&book).unwrap();
    assert_eq!(json, r#"{"title":"Dune","published":1965,"tags":["sf","classic"]}"#);
    assert_eq!(serde_json::from_str::<Book>(&json).unwrap(), book);
    let untagged: Book = serde_json::from_str(r#"{"title":"Emma","published":1815}"#).unwrap();
    assert_eq!(untagged, Book { title: "Emma".into(), year: 1815, tags: Vec::new() });
}

#[test]
fn c02_settings() {
    let full: Settings = serde_json::from_str(r#"{"name": "api", "port": 3000, "debug": true}"#).unwrap();
    assert_eq!(full, Settings { name: "api".into(), port: 3000, debug: true });
    let short: Settings = serde_json::from_str(r#"{"name": "web"}"#).unwrap();
    assert_eq!(short, Settings { name: "web".into(), port: 8080, debug: false });
    assert!(serde_json::from_str::<Settings>(r#"{"port": 1}"#).is_err());
}

#[test]
fn c03_user() {
    let user = User { user_name: "ada".into(), created_at: 1700000000, password: "secret".into(), nickname: None };
    assert_eq!(serde_json::to_string(&user).unwrap(), r#"{"userName":"ada","createdAt":1700000000}"#);
    let back: User = serde_json::from_str(r#"{"userName":"bo","createdAt":5,"nickname":"B","password":"x"}"#).unwrap();
    assert_eq!(back, User { user_name: "bo".into(), created_at: 5, password: String::new(), nickname: Some("B".into()) });
}

#[test]
fn c04_shape() {
    let shapes = vec![Shape::Circle { radius: 1.5 }, Shape::Rectangle { width: 2.0, height: 3.0 }];
    let json = serde_json::to_value(&shapes).unwrap();
    assert_eq!(json, json!([{"kind": "circle", "radius": 1.5}, {"kind": "rectangle", "width": 2.0, "height": 3.0}]));
    assert_eq!(serde_json::from_value::<Vec<Shape>>(json).unwrap(), shapes);
    assert!(serde_json::from_str::<Shape>(r#"{"kind": "triangle"}"#).is_err());
}

#[test]
fn c05_order_total() {
    assert_eq!(order_total(r#"{"items": [{"price": 2.5, "quantity": 2}, {"price": 1, "quantity": 3}]}"#), Some(8.0));
    assert_eq!(order_total(r#"{"items": []}"#), Some(0.0));
    assert_eq!(order_total(r#"{"items": [{"price": 2.5}]}"#), None);
    assert_eq!(order_total(r#"{"things": []}"#), None);
    assert_eq!(order_total("{broken"), None);
}

#[test]
fn c06_error_line() {
    assert_eq!(error_line(r#"{"a": 1}"#), None);
    assert_eq!(error_line("{\n  \"a\": 1,\n  \"b\": oops\n}"), Some(3));
    assert_eq!(error_line("[1, 2,\n]"), Some(2));
}

#[test]
fn c07_rename_keys() {
    let mut value = json!({"id": 1, "child": {"id": 2, "list": [{"id": 3}, {"other": 4}]}, "ids": [5]});
    rename_keys(&mut value, "id", "key");
    assert_eq!(value, json!({"key": 1, "child": {"key": 2, "list": [{"key": 3}, {"other": 4}]}, "ids": [5]}));
}

#[test]
fn c08_merge_patch() {
    let mut target = json!({"title": "Goodbye!", "author": {"given": "John", "family": "Doe"}, "tags": ["example", "sample"], "content": "This will be unchanged"});
    let patch = json!({"title": "Hello!", "phone": "+01-123-456-7890", "author": {"family": null}, "tags": ["example"]});
    merge_patch(&mut target, &patch);
    assert_eq!(
        target,
        json!({"title": "Hello!", "author": {"given": "John"}, "tags": ["example"], "content": "This will be unchanged", "phone": "+01-123-456-7890"})
    );
    let mut scalar = json!({"a": 1});
    merge_patch(&mut scalar, &json!(["whole"]));
    assert_eq!(scalar, json!(["whole"]));
    let mut not_object = json!("text");
    merge_patch(&mut not_object, &json!({"a": {"b": 1}}));
    assert_eq!(not_object, json!({"a": {"b": 1}}));
}
