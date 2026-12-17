// 224: Documentation and doctests
//
// /// comments document the item below them, and //! comments document the
// crate or module they are in. They are Markdown. `cargo doc` turns them into
// web pages like those on docs.rs, and `cargo doc --open` opens them.
//
// Code blocks in doc comments are doctests: `cargo test` compiles and runs
// each one as a small program, so examples in documentation cannot go out of
// date. Marks after ``` change that: should_panic, no_run (compile only), and
// ignore. Lines that start with `# ` run, but are hidden from the page.
//
// Run: ./run 224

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
    let target_text = target.display().to_string();
    print!("{}", String::from_utf8_lossy(&output.stdout).replace(&target_text, "target"));
    for line in String::from_utf8_lossy(&output.stderr).lines() {
        if line.contains("Generated") || line.starts_with("error") {
            println!("{}", line.trim().replace(&target_text, "target"));
        }
    }
}

fn main() {
    let demo = Path::new(env!("CARGO_MANIFEST_DIR")).join("24_cargo_and_tooling/demo");
    let target = std::env::temp_dir().join(format!("lesson-224-{}", std::process::id()));

    let library = std::fs::read_to_string(demo.join("shapes/src/lib.rs")).unwrap();
    let end = library.find("/// The area of a triangle").unwrap();
    println!("--- shapes/src/lib.rs (the start)\n{}", &library[..end]);

    println!("$ cd 24_cargo_and_tooling/demo");
    cargo(&demo, &target, &["test", "-p", "shapes", "--doc"]);
    cargo(&demo, &target, &["doc", "-p", "shapes", "--no-deps"]);
    println!("(open target/doc/shapes/index.html in a browser, or use cargo doc --open)");

    let _ = std::fs::remove_dir_all(&target);
}

// TRY IT: run `cargo doc --open` in the repository folder. Every lesson is a
// crate, so you get a page for each. Then break an example in
// shapes/src/lib.rs and run the doctests again.
