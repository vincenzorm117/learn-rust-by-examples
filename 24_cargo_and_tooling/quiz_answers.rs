// Worked answers for quiz 24: Cargo and tooling
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Find a key's value in the [package] table of a Cargo.toml, such as
// "name" in the line `name = "app"`. Answer None if there is no such key in
// [package]; keys in other tables do not count. Values are always in double
// quotes. (Lesson 219)
fn package_value(cargo_toml: &str, key: &str) -> Option<String> {
    let mut in_package = false;
    for line in cargo_toml.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_package = line == "[package]";
        } else if in_package {
            if let Some((name, value)) = line.split_once('=') {
                if name.trim() == key {
                    return Some(value.trim().trim_matches('"').to_string());
                }
            }
        }
    }
    None
}

// 2. The folder in target/ that a profile's files go to. Cargo's built-in
// profiles dev and test use "debug", bench uses "release", and every other
// profile uses its own name. (Lesson 220)
fn profile_folder(profile: &str) -> &str {
    match profile {
        "dev" | "test" => "debug",
        "bench" => "release",
        other => other,
    }
}

// 3. The text of a [profile.tiny] table for a Cargo.toml. It starts from
// release, optimises for size, and aborts on panic instead of unwinding. The
// test builds a program with it and checks the panic. (Lesson 220)
fn tiny_profile() -> &'static str {
    r#"[profile.tiny]
inherits = "release"
opt-level = "z"
panic = "abort"
"#
}

// 4. The files of a workspace, as (path, contents) pairs, with two members:
// a library package `greeting`, with a function `hello` that returns the
// String "hello, workspace", and a program package `cli` that prints it,
// using greeting as a path dependency. Use the 2024 edition. The test runs
// `cargo run -p cli` in it. (Lesson 221)
fn workspace_files() -> Vec<(&'static str, &'static str)> {
    vec![
        ("Cargo.toml", "[workspace]\nmembers = [\"greeting\", \"cli\"]\nresolver = \"3\"\n"),
        (
            "greeting/Cargo.toml",
            "[package]\nname = \"greeting\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
        ),
        (
            "greeting/src/lib.rs",
            "pub fn hello() -> String {\n    \"hello, workspace\".to_string()\n}\n",
        ),
        (
            "cli/Cargo.toml",
            r#"[package]
name = "cli"
version = "0.1.0"
edition = "2024"

[dependencies]
greeting = { path = "../greeting" }
"#,
        ),
        ("cli/src/main.rs", "fn main() {\n    println!(\"{}\", greeting::hello());\n}\n"),
    ]
}

// 5. The src/lib.rs of a package with a feature `loud`. Its function
// `greet` returns "HELLO" when the feature is on, and "hello" when it is off.
// The test writes the Cargo.toml, which has `[features] loud = []`, and a
// main.rs that prints modes::greet(). (Lesson 222)
fn featured_library() -> &'static str {
    r#"
#[cfg(feature = "loud")]
pub fn greet() -> &'static str {
    "HELLO"
}

#[cfg(not(feature = "loud"))]
pub fn greet() -> &'static str {
    "hello"
}
"#
}

// 6. A build.rs that writes a file numbers.rs to OUT_DIR, holding
// `pub const SQUARES: [u32; 10] = [0, 1, 4, ..., 81];`, the squares of 0 to
// 9. Build the list with code, not by hand. The test's main.rs include!s the
// file and prints the sum. (Lesson 223)
fn squares_build_script() -> &'static str {
    r#"
use std::path::PathBuf;

fn main() {
    let squares: Vec<String> = (0..10_u32).map(|n| (n * n).to_string()).collect();
    let code = format!("pub const SQUARES: [u32; 10] = [{}];\n", squares.join(", "));
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    std::fs::write(out.join("numbers.rs"), code).unwrap();
    println!("cargo::rerun-if-changed=build.rs");
}
"#
}

// 7. The src/lib.rs of a library `halves`, with one function: `halve(x: u32)
// -> u32` divides by 2, and panics if x is odd. Document it with two
// examples: one that shows it working, and one, marked should_panic, that
// shows the panic. The test runs the doctests. (Lesson 224)
fn documented_library() -> &'static str {
    r#"
/// Divides an even number by two.
///
/// ```
/// assert_eq!(halves::halve(10), 5);
/// ```
///
/// Odd numbers cannot be halved exactly, so they panic:
///
/// ```should_panic
/// halves::halve(7);
/// ```
pub fn halve(x: u32) -> u32 {
    assert!(x % 2 == 0, "{x} is odd");
    x / 2
}
"#
}

// 8. clippy has several complaints about this program. Answer with a
// version that prints the same and passes `cargo clippy -- -D warnings`
// (every warning is an error). (Lesson 225)
//
//     fn main() {
//         let names = vec!["Ada", "Grace", "Linus"];
//         let mut count = 0;
//         for i in 0..names.len() {
//             if names[i].len() > 3 == true {
//                 count = count + 1;
//             }
//         }
//         println!("{}", count);
//     }
fn clippy_clean() -> &'static str {
    // The complaints: a vec! that could be an array, a loop over indexes
    // instead of the items, `== true`, `count = count + 1`, and a variable
    // that could go inside {}. Counting with filter fixes most at once.
    r#"
fn main() {
    let names = ["Ada", "Grace", "Linus"];
    let count = names.iter().filter(|name| name.len() > 3).count();
    println!("{count}");
}
"#
}
