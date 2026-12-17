// Worked answers for quiz 34: serde and JSON
//
// There is often more than one good answer. If the tests pass, yours is fine.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

// 1. Add attributes, so that in JSON the year is called "published", and
// missing tags mean an empty list. (Lessons 272 and 274)
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Book {
    title: String,
    #[serde(rename = "published")]
    year: u16,
    #[serde(default)]
    tags: Vec<String>,
}

// 2. Add attributes, so that a missing port means 8080, a missing `debug`
// means false, and a missing `name` is still an error. (Lessons 273 and 274)
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Settings {
    name: String,
    #[serde(default = "default_port")]
    port: u16,
    #[serde(default)]
    debug: bool,
}

fn default_port() -> u16 {
    8080
}

// 3. Add attributes, so that the JSON uses camelCase names, `password`
// never appears in it (and is empty after reading), and `nickname` is left
// out when it is None. (Lesson 274)
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct User {
    user_name: String,
    created_at: u64,
    #[serde(skip)]
    password: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    nickname: Option<String>,
}

// 4. Add attributes for JSON like {"kind": "circle", "radius": 1.5} and
// {"kind": "rectangle", "width": 2.0, "height": 3.0}. (Lesson 275)
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
}

// 5. Read an order such as {"items": [{"price": 2.5, "quantity": 2}, ...]}
// and answer the total of price times quantity. Answer None if the JSON is
// broken or something is missing. Use Value. (Lesson 276)
fn order_total(json: &str) -> Option<f64> {
    let order: Value = serde_json::from_str(json).ok()?;
    let mut total = 0.0;
    for item in order["items"].as_array()? {
        total += item["price"].as_f64()? * item["quantity"].as_f64()?;
    }
    Some(total)
}

// 6. Where JSON is broken: the line number of the error, or None if the
// text is valid JSON. (Lesson 273)
fn error_line(json: &str) -> Option<usize> {
    serde_json::from_str::<Value>(json).err().map(|error| error.line())
}

// 7. Rename every object key `from` to `to`, also inside nested objects and
// arrays. (Lesson 276)
fn rename_keys(value: &mut Value, from: &str, to: &str) {
    match value {
        Value::Object(map) => {
            if let Some(moved) = map.remove(from) {
                map.insert(to.to_string(), moved);
            }
            for child in map.values_mut() {
                rename_keys(child, from, to);
            }
        }
        Value::Array(items) => {
            for item in items {
                rename_keys(item, from, to);
            }
        }
        _ => {}
    }
}

// 8. Apply a JSON Merge Patch (RFC 7386) to `target`: if the patch is an
// object, each of its keys replaces the same key in target, recursively for
// objects, and a null removes the key. A patch that is not an object
// replaces target completely. (Lesson 276)
fn merge_patch(target: &mut Value, patch: &Value) {
    let Value::Object(changes) = patch else {
        *target = patch.clone();
        return;
    };
    if !target.is_object() {
        *target = json!({});
    }
    let fields = target.as_object_mut().unwrap();
    for (key, change) in changes {
        if change.is_null() {
            fields.remove(key);
        } else {
            merge_patch(fields.entry(key).or_insert(Value::Null), change);
        }
    }
}
