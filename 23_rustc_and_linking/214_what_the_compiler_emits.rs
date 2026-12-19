// 214: What the compiler produces
//
// A program goes through several forms on its way to machine code: MIR (Rust's
// own simplified form, where borrow checking happens), LLVM IR (the input of
// the LLVM back end), and assembly. --emit asks rustc to write any of them.
// --print answers questions about the compiler itself, such as which targets
// it can build for.
//
// Run: ./run 214

use std::fs;
use std::path::Path;
use std::process::Command;

fn run(dir: &Path, program: &str, args: &[&str]) -> String {
    println!("$ {}", [&[program], args].concat().join(" "));
    let output = Command::new(program)
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap_or_else(|error| panic!("could not start {program}: {error}"));
    print!("{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8_lossy(&output.stdout).into_owned()
}

// Prints the lines of a file from the first one that contains `start`, up to
// and including the first line after it that is exactly `end`.
fn show_part(path: &Path, start: &str, end: &str) {
    let text = fs::read_to_string(path).unwrap();
    let mut lines = text.lines().skip_while(|line| !line.contains(start));
    for line in lines.by_ref() {
        println!("    {line}");
        if line == end {
            break;
        }
    }
}

fn main() {
    let dir = std::env::temp_dir().join(format!("lesson-214-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();

    // no_mangle keeps the name `square`, so it is easy to find in the output.
    let source = "#[unsafe(no_mangle)]
pub fn square(x: i32) -> i32 {
    x * x
}
";
    fs::write(dir.join("square.rs"), source).unwrap();
    // --crate-type=lib: a library, since there is no main.
    run(&dir, "rustc", &["--edition", "2024", "--crate-type=lib", "-O", "--emit=mir,llvm-ir,asm", "square.rs"]);

    println!("\nMIR (square.mir):");
    show_part(&dir.join("square.mir"), "fn square", "}");
    println!("\nLLVM IR (square.ll):");
    show_part(&dir.join("square.ll"), "@square(", "}");
    println!("\nAssembly (square.s):");
    show_part(&dir.join("square.s"), "square:", "\tret");

    // Facts the compiler uses for #[cfg(...)]. Lesson 225 builds for another
    // target.
    println!();
    let cfg = run(&dir, "rustc", &["--print", "cfg"]);
    let wanted = ["target_arch", "target_os", "target_family", "target_pointer_width", "target_endian"];
    for line in cfg.lines().filter(|line| wanted.iter().any(|name| line.starts_with(name))) {
        println!("    {line}");
    }
    let targets = run(&dir, "rustc", &["--print", "target-list"]);
    println!("    {} targets, such as {:?}", targets.lines().count(), targets.lines().take(3).collect::<Vec<_>>());

    fs::remove_dir_all(&dir).unwrap();
}

// TRY IT: change `x * x` to `x * 2` and look at the assembly again. The
// optimiser turns it into an addition or a shift. Then remove -O.
