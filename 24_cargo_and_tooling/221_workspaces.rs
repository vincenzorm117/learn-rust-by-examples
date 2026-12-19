// 221: Packages, workspaces and path dependencies
//
// A package is a folder with a Cargo.toml. It holds at most one library crate
// (src/lib.rs) and any number of programs (src/main.rs, src/bin/*.rs).
//
// A workspace groups several packages that are developed together: they share
// one Cargo.lock and one target folder, and `cargo build` builds them all.
// One package uses another through a path dependency, which works like a
// crates.io dependency but points to a folder.
//
// Run: ./run 221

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
    let target_text = target.display().to_string();
    print!("{}", String::from_utf8_lossy(&output.stderr).replace(&target_text, "target"));
}

fn show(demo: &Path, file: &str) {
    println!("--- {file}");
    let text = std::fs::read_to_string(demo.join(file)).unwrap();
    // Leave out the comment lines at the top.
    for line in text.lines().skip_while(|line| line.starts_with('#') || line.is_empty()) {
        println!("{line}");
    }
    println!();
}

fn main() {
    let demo = Path::new(env!("CARGO_MANIFEST_DIR")).join("24_cargo_and_tooling/demo");
    let target = std::env::temp_dir().join(format!("lesson-221-{}", std::process::id()));

    println!("24_cargo_and_tooling/demo/");
    println!("    Cargo.toml          the workspace: lists its members");
    println!("    shapes/             a library package");
    println!("        Cargo.toml");
    println!("        src/lib.rs");
    println!("    app/                a program that uses shapes");
    println!("        Cargo.toml");
    println!("        build.rs        (lesson 223)");
    println!("        c/answer.c");
    println!("        src/main.rs\n");

    show(&demo, "app/Cargo.toml");

    println!("$ cd 24_cargo_and_tooling/demo");
    // -p (--package) picks one member. Without it, cargo builds them all.
    cargo(&demo, &target, &["run", "-q", "-p", "app"]);
    // The dependency tree, as Cargo sees it.
    cargo(&demo, &target, &["tree", "-p", "app"]);
    // --workspace: every member at once.
    cargo(&demo, &target, &["check", "--workspace"]);

    let _ = std::fs::remove_dir_all(&target);
}

// TRY IT: add a third package to the workspace with `cargo new` in the demo
// folder (it adds itself to `members`), make it depend on shapes, and run it.
