// 222: Features: optional parts of a crate
//
// A feature is a name, listed under [features] in Cargo.toml, that turns on
// code marked #[cfg(feature = "name")]. Code for a feature that is off is not
// compiled at all, so features keep builds small and let users skip
// dependencies they do not need. A feature can turn on other features,
// also in dependencies ("shapes/describe").
//
// You choose features with --features, --all-features and
// --no-default-features. This repository uses one too: the bonus lessons
// with crates need `--features crates` (section 34).
//
// Run: ./run 222

use std::path::Path;
use std::process::Command;

fn cargo(dir: &Path, target: &Path, args: &[&str]) {
    println!("$ cargo {}", args.join(" "));
    let output = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string()))
        .args(args)
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", target)
        .env("CARGO_TERM_COLOR", "never")
        .output()
        .expect("could not start cargo");
    print!("{}", String::from_utf8_lossy(&output.stdout));
    // Only the first line of an error, which says what went wrong.
    if let Some(line) = String::from_utf8_lossy(&output.stderr).lines().find(|line| line.starts_with("error")) {
        println!("{line}");
    }
}

fn main() {
    let demo = Path::new(env!("CARGO_MANIFEST_DIR")).join("24_cargo_and_tooling/demo");
    let target = std::env::temp_dir().join(format!("lesson-222-{}", std::process::id()));

    println!("app/Cargo.toml:      words = [\"shapes/describe\"]");
    println!("shapes/Cargo.toml:   describe = []");
    println!("shapes/src/lib.rs:   #[cfg(feature = \"describe\")] pub fn describe(...)\n");

    println!("$ cd 24_cargo_and_tooling/demo");
    cargo(&demo, &target, &["run", "-q", "-p", "app"]);
    cargo(&demo, &target, &["run", "-q", "-p", "app", "--features", "words"]);
    cargo(&demo, &target, &["run", "-q", "-p", "app", "--features", "colour"]);

    // cfg! asks the same question as #[cfg], as a bool, at compile time. Both
    // also answer questions about the target, such as the operating system.
    println!("\nthis lesson: unix = {}, macos = {}, 64-bit = {}", cfg!(unix), cfg!(target_os = "macos"), cfg!(target_pointer_width = "64"));

    let _ = std::fs::remove_dir_all(&target);
}

// TRY IT: add a `default = ["words"]` line to app's [features], then run app
// with and without --no-default-features.
