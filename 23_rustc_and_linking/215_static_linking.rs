// 215: Libraries and static linking
//
// A library crate compiled with --crate-type=rlib becomes a `.rlib` file:
// compiled code plus the metadata that the compiler needs to type-check calls
// into it. --extern name=path makes it available to another crate under that
// name, just like a dependency in Cargo.toml.
//
// Linking Rust libraries is static: the code a program uses is copied into
// it. The finished program no longer needs the .rlib, which is why Rust
// programs are easy to ship as a single file.
//
// Run: ./run 215

use std::fs;
use std::path::Path;
use std::process::Command;

fn run(dir: &Path, program: &str, args: &[&str]) {
    println!("$ {}", [&[program], args].concat().join(" "));
    let output = Command::new(program)
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap_or_else(|error| panic!("could not start {program}: {error}"));
    print!("{}", String::from_utf8_lossy(&output.stdout));
    print!("{}", String::from_utf8_lossy(&output.stderr));
}

fn main() {
    let dir = std::env::temp_dir().join(format!("lesson-215-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();

    let library = "pub fn greet(name: &str) -> String {
    format!(\"Hello, {name}!\")
}
";
    fs::write(dir.join("greet.rs"), library).unwrap();
    run(&dir, "rustc", &["--edition", "2024", "--crate-type=rlib", "greet.rs"]);
    run(&dir, "ls", &[]); // libgreet.rlib: lib + crate name + .rlib

    let program = "fn main() {
    println!(\"{}\", greet::greet(\"Ada\"));
}
";
    fs::write(dir.join("main.rs"), program).unwrap();
    // Without --extern, `greet::` would be an unknown name (E0433).
    run(&dir, "rustc", &["--edition", "2024", "main.rs", "--extern", "greet=libgreet.rlib"]);
    run(&dir, "./main", &[]);

    // The program carries its own copy of greet, so the library can go.
    fs::remove_file(dir.join("libgreet.rlib")).unwrap();
    println!("(deleted libgreet.rlib)");
    run(&dir, "./main", &[]);

    // -L adds a folder to search, so --extern needs only the name. This is
    // exactly how cargo passes dependencies; `cargo build -v` shows it.
    fs::create_dir_all(dir.join("deps")).unwrap();
    run(&dir, "rustc", &["--edition", "2024", "--crate-type=rlib", "--out-dir", "deps", "greet.rs"]);
    run(&dir, "rustc", &["--edition", "2024", "-o", "main2", "main.rs", "-L", "deps", "--extern", "greet"]);
    run(&dir, "./main2", &[]);

    fs::remove_dir_all(&dir).unwrap();
}

// TRY IT: make greet a private function (remove pub) and rebuild the library.
// What does rustc say when it compiles main.rs?
