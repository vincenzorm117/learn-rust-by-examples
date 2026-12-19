// 225: The everyday toolbox
//
// Tools you will use all the time:
//
// rustup                   installs and updates Rust: `rustup update`
// rustup toolchain list    stable, beta and nightly can live side by side;
//                          `cargo +nightly build` picks one for one command
// rustup component add     extra tools, such as clippy, rustfmt, rust-src
// rustup target add        the standard library for another platform, for
//                          cross-compiling with `cargo build --target`
// cargo new / cargo init   start a package (--lib for a library)
// cargo check              type-check without building: the fastest feedback
// cargo fmt                format the code the standard way
// cargo clippy             hundreds of extra lints for common mistakes
// cargo add / cargo remove change [dependencies]
// cargo tree               show the dependency tree
// cargo install NAME       build and install a program from crates.io
// cargo doc --open         documentation for your code and its dependencies
//
// This lesson runs some of them on a throwaway package. Missing tools are
// reported, not fatal: if you installed Rust some other way than rustup (with
// Homebrew, for example), there is no rustup command.
//
// Run: ./run 225

use std::path::Path;
use std::process::Command;

// Removes the escape codes that some tools use for colours.
fn without_colours(text: &str) -> String {
    let mut result = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // An escape code ends with a letter, such as m or B.
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            result.push(c);
        }
    }
    result
}

fn run(dir: &Path, program: &str, args: &[&str]) -> bool {
    println!("$ {}", [&[program], args].concat().join(" "));
    match Command::new(program).args(args).current_dir(dir).env("CARGO_TERM_COLOR", "never").output() {
        Ok(output) => {
            print!("{}", without_colours(&String::from_utf8_lossy(&output.stdout)));
            for line in without_colours(&String::from_utf8_lossy(&output.stderr)).lines() {
                // Leave out progress lines such as "Compiling" and "Finished".
                let trimmed = line.trim_start();
                if !["Compiling", "Finished", "Checking", "Creating", "Blocking", "note: see more"].iter().any(|word| trimmed.starts_with(word)) {
                    println!("{line}");
                }
            }
            output.status.success()
        }
        Err(error) => {
            println!("({program} is not available: {error})");
            false
        }
    }
}

fn main() {
    let dir = std::env::temp_dir().join(format!("lesson-225-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    if run(&dir, "rustup", &["show", "active-toolchain"]) {
        run(&dir, "rustup", &["target", "list", "--installed"]);
    }

    run(&dir, "cargo", &["new", "--vcs", "none", "scratch"]);
    let package = dir.join("scratch");
    // Code that works, but that rustfmt and clippy have opinions about.
    let messy = "fn main(){
    let numbers=vec![1,2,3];
    let ready = true;
    if ready == true { println!(\"{}\", numbers.len()) }
}
";
    std::fs::write(package.join("src/main.rs"), messy).unwrap();

    run(&package, "cargo", &["check"]);
    run(&package, "cargo", &["fmt", "--check"]); // shows what fmt would change
    run(&package, "cargo", &["clippy", "-q"]);
    run(&package, "cargo", &["fmt"]);
    println!("--- src/main.rs after cargo fmt\n{}", std::fs::read_to_string(package.join("src/main.rs")).unwrap());

    // Cross-compiling needs the standard library for the other target.
    let other = if cfg!(target_arch = "aarch64") { "x86_64-apple-darwin" } else { "aarch64-apple-darwin" };
    if cfg!(target_os = "macos") && !run(&package, "cargo", &["build", "-q", "--target", other]) {
        println!("(to build for {other}, first run: rustup target add {other})");
    }

    std::fs::remove_dir_all(&dir).unwrap();
}

// TRY IT: run `cargo clippy` in this repository. Then try
// `cargo clippy -- -W clippy::pedantic` for the much stricter lints.
