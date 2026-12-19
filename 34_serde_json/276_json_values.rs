// 276: JSON without a type: Value and json!
//
// Sometimes you do not know the shape of the JSON in advance, or only need
// a few parts of it. serde_json::Value holds any JSON: Null, Bool, Number,
// String, Array or Object. You index into it like a map or a list (a missing
// key gives Null instead of panicking), and ask with as_str, as_i64 and so
// on. The json! macro writes a Value in JSON syntax, with Rust expressions
// inside.
//
// to_writer and from_reader work with any Write and Read (section 27), such
// as files.
//
// Run: ./run 276

use serde_json::{Value, json};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let response: Value = serde_json::from_str(
        r#"{
            "status": "ok",
            "data": {"users": [{"name": "Ada", "age": 36}, {"name": "Linus", "age": 55}]},
            "next": null
        }"#,
    )?;

    println!("{}", response["status"]);
    println!("{:?}", response["status"].as_str());
    println!("{}", response["data"]["users"][1]["name"]);
    println!("{}", response["data"]["missing"]["deeper"]); // Null, no panic
    println!("{:?}", response.pointer("/data/users/0/age")); // a JSON Pointer path

    let total_age: i64 = response["data"]["users"].as_array().unwrap().iter().filter_map(|user| user["age"].as_i64()).sum();
    println!("total age {total_age}");

    // Building and changing JSON.
    let name = "Grace";
    let mut user = json!({
        "name": name,
        "languages": ["COBOL", "FLOW-MATIC"],
        "born": 1906,
        "admin": false
    });
    user["admin"] = json!(true);
    user["languages"].as_array_mut().unwrap().push(json!("English"));
    user.as_object_mut().unwrap().remove("born");
    println!("{user}");

    // Between Value and typed structs.
    #[derive(Debug, serde::Deserialize)]
    #[allow(dead_code)]
    struct User {
        name: String,
        age: u32,
    }
    let first: User = serde_json::from_value(response["data"]["users"][0].clone())?;
    println!("{first:?}");

    // Files: write, then read back.
    let path = std::env::temp_dir().join(format!("lesson-276-{}.json", std::process::id()));
    serde_json::to_writer_pretty(std::fs::File::create(&path)?, &user)?;
    let reread: Value = serde_json::from_reader(std::io::BufReader::new(std::fs::File::open(&path)?))?;
    println!("same after the round trip: {}", reread == user);
    std::fs::remove_file(&path)?;
    Ok(())
}

// TRY IT: write a function that prints every key path in a Value, such as
// data.users[0].name, by walking objects and arrays recursively.
