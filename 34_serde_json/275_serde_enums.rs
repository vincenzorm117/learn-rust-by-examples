// 275: Enums in JSON
//
// JSON has no enums, so serde offers several ways to write one. The default,
// "externally tagged", wraps the data in an object named after the variant.
// Many APIs use an "internally tagged" form instead, with a field that says
// which kind of object it is: #[serde(tag = "type")]. "untagged" tries each
// variant in turn, for JSON that varies in shape without saying so.
//
// Unit variants (with no data) are plain strings.
//
// Run: ./run 275

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Status {
    Active,
    Suspended,
}

#[derive(Debug, Serialize, Deserialize)]
enum External {
    Circle { radius: f64 },
    Square(f64),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Event {
    Login { user: String },
    Purchase { user: String, cents: u64 },
    Logout,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
enum IdOrName {
    Id(u64),
    Name(String),
}

fn main() -> Result<(), serde_json::Error> {
    println!("{}", serde_json::to_string(&[Status::Active, Status::Suspended])?);
    println!("{}", serde_json::to_string(&[External::Circle { radius: 1.0 }, External::Square(2.0)])?);

    let events = vec![
        Event::Login { user: "ada".into() },
        Event::Purchase { user: "ada".into(), cents: 1299 },
        Event::Logout,
    ];
    let json = serde_json::to_string_pretty(&events)?;
    println!("{json}");

    // Reading picks the variant from the "type" field.
    let incoming: Vec<Event> = serde_json::from_str(r#"[{"type": "purchase", "cents": 5, "user": "bo"}, {"type": "logout"}]"#)?;
    println!("{incoming:?}");
    println!("{}", serde_json::from_str::<Event>(r#"{"type": "refund"}"#).unwrap_err());

    let mixed: Vec<IdOrName> = serde_json::from_str(r#"[42, "grace", 7]"#)?;
    println!("{mixed:?}");
    Ok(())
}

// TRY IT: try #[serde(tag = "type", content = "data")] on Event ("adjacently
// tagged") and see where the fields go.
