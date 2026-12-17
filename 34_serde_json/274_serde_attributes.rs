// 274: Shaping the JSON with attributes
//
// JSON from other programs rarely follows Rust's naming, and some fields
// should be optional or hidden. #[serde(...)] attributes change how a type
// maps to JSON without changing the Rust code that uses it:
//
// rename_all = "camelCase"   on the type: user_name <-> userName
// rename = "id"              one field under another name
// default                    use Default::default() when missing
// default = "path"           or call this function
// skip_serializing_if = ...  leave the field out of the output if...
// skip                       never read or write this field
// alias = "..."              accept another name when reading
// flatten                    put a struct's fields in the outer object
//
// Run: ./run 274

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Account {
    #[serde(rename = "id")]
    account_id: u64,
    display_name: String,
    #[serde(alias = "mail")]
    email_address: String,
    #[serde(default)]
    is_admin: bool,
    #[serde(default = "default_theme")]
    theme: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    nickname: Option<String>,
    #[serde(skip)]
    session_cache: Vec<u8>, // never in JSON; Default when reading
    #[serde(flatten)]
    address: Address,
}

#[derive(Debug, Serialize, Deserialize)]
struct Address {
    city: String,
    country: String,
}

fn default_theme() -> String {
    "light".to_string()
}

fn main() -> Result<(), serde_json::Error> {
    let json = r#"{
        "id": 7,
        "displayName": "Ada",
        "mail": "ada@example.com",
        "city": "London",
        "country": "UK"
    }"#;
    let account: Account = serde_json::from_str(json)?;
    println!("{account:#?}");

    let mut account = account;
    account.session_cache = vec![1, 2, 3];
    println!("{}", serde_json::to_string_pretty(&account)?);

    account.nickname = Some("Countess".to_string());
    println!("{}", serde_json::to_string(&account)?);
    Ok(())
}

// TRY IT: add `#[serde(rename_all = "SCREAMING_SNAKE_CASE")]` instead of
// camelCase, and look at the output.
