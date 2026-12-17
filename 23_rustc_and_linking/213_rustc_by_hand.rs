// 213: Compiling with rustc by hand
//
// Cargo is a front end: in the end, every Rust program is built by the
// compiler, `rustc`. You can call it yourself on a single file. It writes a
// program next to the source, named after the file.
//
// This lesson and the rest of the section are small driver programs: they
// write source files into a temporary folder, run the real tools there, and
// print each command before its output, like a terminal would. Type the same
// commands yourself to try them. (std::process::Command, which runs them, is
// explained in section 26.)
//
// Run: ./run 213

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

// Runs a command in `dir`, after printing it the way you would type it.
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
    let dir = std::env::temp_dir().join(format!("lesson-213-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();

    run(&dir, "rustc", &["--version"]);

    fs::write(dir.join("hello.rs"), "fn main() {\n    println!(\"Hello from rustc\");\n}\n").unwrap();
    run(&dir, "rustc", &["hello.rs"]); // writes ./hello (hello.exe on Windows)
    run(&dir, "./hello", &[]);

    // Without --edition, rustc uses the 2015 edition. Cargo always passes the
    // edition from Cargo.toml, which is why you rarely see this flag.
    run(&dir, "rustc", &["--edition", "2024", "-o", "greeter", "hello.rs"]);
    run(&dir, "./greeter", &[]);

    // A debug build (the default) compiles fast and runs slowly. -O asks for
    // optimisation, the same as -C opt-level=3; that is what cargo's
    // --release does.
    let busy = "fn main() {
    let mut total: u64 = 0;
    for i in 0..300_000_000_u64 {
        total = total.wrapping_add(i * i % 7);
    }
    println!(\"{total}\");
}
";
    fs::write(dir.join("busy.rs"), busy).unwrap();
    run(&dir, "rustc", &["--edition", "2024", "-o", "busy_debug", "busy.rs"]);
    run(&dir, "rustc", &["--edition", "2024", "-O", "-o", "busy_fast", "busy.rs"]);

    for name in ["busy_debug", "busy_fast"] {
        let size = fs::metadata(dir.join(name)).unwrap().len();
        let start = Instant::now();
        let output = Command::new(dir.join(name)).output().unwrap();
        let answer = String::from_utf8_lossy(&output.stdout);
        println!("{name}: {size} bytes, printed {} in {:?}", answer.trim(), start.elapsed());
    }

    fs::remove_dir_all(&dir).unwrap();
}

// TRY IT: copy one of your earlier lessons to a folder of your own, build it
// with rustc, and run it. Then try `rustc --help` and `rustc -C help`.
