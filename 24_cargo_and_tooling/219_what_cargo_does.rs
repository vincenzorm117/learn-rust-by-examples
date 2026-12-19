// 219: What Cargo does for you
//
// `cargo build` reads Cargo.toml, works out the order to build the packages
// in, and calls rustc once for each crate, with many flags you would
// otherwise type yourself (lesson 215). `-v` shows those calls.
//
// Cargo also tells your code about the package through environment variables
// at compile time, such as CARGO_PKG_NAME, which env! reads.
//
// This lesson drives the small workspace in 24_cargo_and_tooling/demo, with
// a temporary target folder so that everything is built from scratch.
//
// Run: ./run 219

use std::path::Path;
use std::process::Command;

fn cargo(dir: &Path, target: &Path, args: &[&str]) -> String {
    println!("$ cargo {}", args.join(" "));
    let output = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string()))
        .args(args)
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", target)
        .env("CARGO_TERM_COLOR", "never")
        .output()
        .expect("could not start cargo");
    String::from_utf8_lossy(&output.stdout).into_owned() + &String::from_utf8_lossy(&output.stderr)
}

fn main() {
    // Facts that Cargo passed in when it compiled this lesson.
    println!("this lesson is part of {} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    println!("its Cargo.toml is in {}", env!("CARGO_MANIFEST_DIR"));
    println!("debug assertions on: {}", cfg!(debug_assertions)); // off with --release
    println!("the program is {}", std::env::current_exe().unwrap().display());

    let demo = Path::new(env!("CARGO_MANIFEST_DIR")).join("24_cargo_and_tooling/demo");
    let target = std::env::temp_dir().join(format!("lesson-219-{}", std::process::id()));
    println!("\n$ cd 24_cargo_and_tooling/demo");

    let log = cargo(&demo, &target, &["build", "-v", "-p", "shapes"]);
    // Shorten the paths, so the flags are easier to read.
    let target_text = target.display().to_string();
    for line in log.lines() {
        let line = line.trim().replace(&target_text, "target");
        if let Some(command) = line.strip_prefix("Running `") {
            println!("  {}", command.trim_end_matches('`'));
        } else {
            println!("{line}");
        }
    }

    // Everything Cargo makes goes into the target folder, by profile.
    println!("\n$ ls target/debug");
    let mut names: Vec<String> = std::fs::read_dir(target.join("debug"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    println!("{}", names.join("  "));

    std::fs::remove_dir_all(&target).unwrap();
}

// TRY IT: run `cargo build -v` in the demo folder twice. The second time,
// Cargo says "Fresh": it rebuilds only what changed.
