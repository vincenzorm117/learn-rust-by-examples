// 272: serde: turning data into JSON and back
//
// serde is the standard way to convert Rust values to and from formats such
// as JSON, TOML and YAML. It is two crates working together: `serde` has the
// traits Serialize and Deserialize, which you derive, and a format crate,
// here `serde_json`, does the reading and writing.
//
// This section uses crates from crates.io (lesson 221 explains
// dependencies). They are listed in Cargo.toml as optional, behind the
// `crates` feature, and ./run turns it on for you:
//
//     cargo run --features crates --bin 272_serde_basics
//
// Run: ./run 272

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Recipe {
    name: String,
    minutes: u32,
    vegetarian: bool,
    ingredients: Vec<Ingredient>,
    rating: Option<f32>, // None becomes null
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Ingredient {
    item: String,
    grams: u32,
}

fn main() -> Result<(), serde_json::Error> {
    let pancakes = Recipe {
        name: "Pancakes".to_string(),
        minutes: 20,
        vegetarian: true,
        ingredients: vec![
            Ingredient { item: "flour".to_string(), grams: 200 },
            Ingredient { item: "milk".to_string(), grams: 300 },
        ],
        rating: None,
    };

    // Rust to JSON: compact, or indented for people.
    let compact = serde_json::to_string(&pancakes)?;
    println!("{compact}");
    println!("{}", serde_json::to_string_pretty(&pancakes)?);

    // JSON to Rust: the type to build comes from the annotation.
    let back: Recipe = serde_json::from_str(&compact)?;
    println!("{}", back == pancakes);

    let typed: Vec<Ingredient> = serde_json::from_str(r#"[{"item": "egg", "grams": 50}]"#)?;
    println!("{typed:?}");

    // Many std types work out of the box: tuples, maps, Option, numbers.
    let mut stock = std::collections::BTreeMap::new();
    stock.insert("eggs", 6);
    stock.insert("milk", 1);
    println!("{}", serde_json::to_string(&(stock, [1.5, 2.0], "text", ()))?);
    Ok(())
}

// TRY IT: add a `steps: Vec<String>` field. What happens when you parse the
// old JSON, which has no steps? (Lesson 273 explains.)
