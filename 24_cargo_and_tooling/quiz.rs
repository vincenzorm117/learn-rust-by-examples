// Quiz 24: Cargo and tooling (lessons 219-225)
//
// Replace each todo!() with your own code, then run: ./quiz 24
// Check just one challenge, such as number 3: ./quiz 24 3
// Worked answers: quiz_answers.rs, next to this file
//
// Most answers are files, given as text: the tests write them into a
// temporary package and run cargo on it. Raw strings (lesson 072), such as
// r#"..."#, make it easy to write files that contain quotes. Challenge 8
// needs clippy (rustup component add clippy).

#![allow(unused)]

// 1. Find a key's value in the [package] table of a Cargo.toml, such as
// "name" in the line `name = "app"`. Answer None if there is no such key in
// [package]; keys in other tables do not count. Values are always in double
// quotes. (Lesson 219)
fn package_value(cargo_toml: &str, key: &str) -> Option<String> {
    todo!()
}

// 2. The folder in target/ that a profile's files go to. Cargo's built-in
// profiles dev and test use "debug", bench uses "release", and every other
// profile uses its own name. (Lesson 220)
fn profile_folder(profile: &str) -> &str {
    todo!()
}

// 3. The text of a [profile.tiny] table for a Cargo.toml. It starts from
// release, optimises for size, and aborts on panic instead of unwinding. The
// test builds a program with it and checks the panic. (Lesson 220)
fn tiny_profile() -> &'static str {
    todo!()
}

// 4. The files of a workspace, as (path, contents) pairs, with two members:
// a library package `greeting`, with a function `hello` that returns the
// String "hello, workspace", and a program package `cli` that prints it,
// using greeting as a path dependency. Use the 2024 edition. The test runs
// `cargo run -p cli` in it. (Lesson 221)
fn workspace_files() -> Vec<(&'static str, &'static str)> {
    todo!()
}

// 5. The src/lib.rs of a package with a feature `loud`. Its function
// `greet` returns "HELLO" when the feature is on, and "hello" when it is off.
// The test writes the Cargo.toml, which has `[features] loud = []`, and a
// main.rs that prints modes::greet(). (Lesson 222)
fn featured_library() -> &'static str {
    todo!()
}

// 6. A build.rs that writes a file numbers.rs to OUT_DIR, holding
// `pub const SQUARES: [u32; 10] = [0, 1, 4, ..., 81];`, the squares of 0 to
// 9. Build the list with code, not by hand. The test's main.rs include!s the
// file and prints the sum. (Lesson 223)
fn squares_build_script() -> &'static str {
    todo!()
}

// 7. The src/lib.rs of a library `halves`, with one function: `halve(x: u32)
// -> u32` divides by 2, and panics if x is odd. Document it with two
// examples: one that shows it working, and one, marked should_panic, that
// shows the panic. The test runs the doctests. (Lesson 224)
fn documented_library() -> &'static str {
    todo!()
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
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

use std::path::{Path, PathBuf};
use std::process::Command;

// A fresh folder for one test, holding the given files.
fn package(test: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("quiz-24-{}-{test}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (path, contents) in files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, contents).unwrap();
    }
    dir
}

// Runs cargo in `dir`, and answers with whether it worked and its output.
fn cargo(dir: &Path, args: &[&str]) -> (bool, String, String) {
    let output = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string()))
        .args(args)
        .current_dir(dir)
        .env("CARGO_TERM_COLOR", "never")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    (output.status.success(), stdout, stderr)
}

fn cargo_ok(dir: &Path, args: &[&str]) -> String {
    let (ok, stdout, stderr) = cargo(dir, args);
    assert!(ok, "cargo {} failed:\n{stderr}", args.join(" "));
    stdout
}

const MANIFEST: &str = "[package]\nname = \"modes\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";

#[test]
fn c01_package_value() {
    let toml = "[package]\nname = \"app\"\nversion = \"1.2.0\"\nedition = \"2024\"\n\n[dependencies]\nshapes = { path = \"../shapes\" }\nlicense = \"MIT\"\n";
    assert_eq!(package_value(toml, "name").as_deref(), Some("app"));
    assert_eq!(package_value(toml, "version").as_deref(), Some("1.2.0"));
    assert_eq!(package_value(toml, "license"), None);
    assert_eq!(package_value(toml, "authors"), None);
    assert_eq!(package_value("[workspace]\nname = \"x\"\n", "name"), None);
}

#[test]
fn c02_profile_folder() {
    assert_eq!(profile_folder("dev"), "debug");
    assert_eq!(profile_folder("test"), "debug");
    assert_eq!(profile_folder("release"), "release");
    assert_eq!(profile_folder("bench"), "release");
    assert_eq!(profile_folder("small"), "small");
}

#[test]
fn c03_tiny_profile() {
    let manifest = format!("[package]\nname = \"crash\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n{}", tiny_profile());
    let dir = package("c03", &[("Cargo.toml", &manifest), ("src/main.rs", "fn main() { panic!(\"stop\"); }")]);
    let (_, _, stderr) = cargo(&dir, &["build", "--profile", "tiny", "-v"]);
    assert!(dir.join("target/tiny/crash").exists(), "nothing was built:\n{stderr}");
    assert!(stderr.contains("opt-level=z") || stderr.contains("opt-level=s"), "not optimised for size:\n{stderr}");
    let status = Command::new(dir.join("target/tiny/crash")).output().unwrap().status;
    // An unwinding panic exits with code 101; abort ends the program with a
    // signal instead, so there is no code.
    assert_eq!(status.code(), None, "the panic did not abort: {status}");
}

#[test]
fn c04_workspace() {
    let dir = package("c04", &workspace_files());
    assert_eq!(cargo_ok(&dir, &["run", "-q", "-p", "cli"]).trim(), "hello, workspace");
    let (_, metadata, _) = cargo(&dir, &["metadata", "--no-deps", "--format-version", "1"]);
    assert!(metadata.contains("\"name\":\"greeting\""), "greeting is not a member");
}

#[test]
fn c05_features() {
    let dir = package(
        "c05",
        &[
            ("Cargo.toml", &format!("{MANIFEST}\n[features]\nloud = []\n")),
            ("src/lib.rs", featured_library()),
            ("src/main.rs", "fn main() { println!(\"{}\", modes::greet()); }"),
        ],
    );
    assert_eq!(cargo_ok(&dir, &["run", "-q"]).trim(), "hello");
    assert_eq!(cargo_ok(&dir, &["run", "-q", "--features", "loud"]).trim(), "HELLO");
}

#[test]
fn c06_build_script() {
    let dir = package(
        "c06",
        &[
            ("Cargo.toml", MANIFEST),
            ("build.rs", squares_build_script()),
            (
                "src/main.rs",
                "include!(concat!(env!(\"OUT_DIR\"), \"/numbers.rs\"));\nfn main() { println!(\"{} {}\", SQUARES.iter().sum::<u32>(), SQUARES[9]); }",
            ),
        ],
    );
    assert_eq!(cargo_ok(&dir, &["run", "-q"]).trim(), "285 81");
    assert!(!squares_build_script().contains("81"), "build the list with code");
}

#[test]
fn c07_doctests() {
    let manifest = MANIFEST.replace("modes", "halves");
    let dir = package("c07", &[("Cargo.toml", &manifest), ("src/lib.rs", documented_library())]);
    let output = cargo_ok(&dir, &["test", "--doc"]);
    assert!(output.contains("2 passed"), "expected two passing doctests:\n{output}");
    assert!(output.contains("should panic"), "one example should be should_panic:\n{output}");
    assert!(output.contains(" 0 ignored"), "no ignored examples:\n{output}");
}

#[test]
fn c08_clippy() {
    let dir = package("c08", &[("Cargo.toml", MANIFEST), ("src/main.rs", clippy_clean())]);
    let (ok, _, stderr) = cargo(&dir, &["clippy", "-q", "--", "-D", "warnings"]);
    assert!(ok, "clippy still complains:\n{stderr}");
    assert_eq!(cargo_ok(&dir, &["run", "-q"]).trim(), "2");
}
