// 216: Libraries that C can use
//
// Other languages cannot read an .rlib. For them, rustc builds C-compatible
// libraries:
//
//   --crate-type=staticlib  libNAME.a, copied into the program at link time
//   --crate-type=cdylib     libNAME.dylib (.so on Linux, .dll on Windows),
//                           loaded when the program starts (lesson 217)
//
// Only functions marked `extern "C"` and #[unsafe(no_mangle)] are usable from
// C: the first gives them C's calling convention, the second keeps their name
// as written. Here a C program, built with the system's C compiler `cc`,
// calls Rust.
//
// Run: ./run 216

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
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    print!("{stdout}");
    stdout
}

fn main() {
    let dir = std::env::temp_dir().join(format!("lesson-216-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();

    let library = "#[unsafe(no_mangle)]
pub extern \"C\" fn add(a: i32, b: i32) -> i32 {
    a + b
}
";
    fs::write(dir.join("mathlib.rs"), library).unwrap();

    // --print native-static-libs lists the system libraries that a C program
    // must also link, because the Rust standard library uses them.
    run(&dir, "rustc", &["--edition", "2024", "--crate-type=staticlib", "-O", "--print", "native-static-libs", "mathlib.rs"]);

    // nm lists the names (symbols) in a compiled file. T means "code defined
    // here". On macOS, C names get a leading underscore.
    let symbols = Command::new("nm").arg("libmathlib.a").current_dir(&dir).output().unwrap();
    println!("$ nm libmathlib.a | grep ' T _*add$'");
    for line in String::from_utf8_lossy(&symbols.stdout).lines() {
        if line.ends_with(" T _add") || line.ends_with(" T add") {
            println!("{line}");
        }
    }

    let c_program = "#include <stdio.h>

int add(int a, int b); /* the declaration that C needs: Rust's add */

int main(void) {
    printf(\"C says 2 + 3 = %d\\n\", add(2, 3));
    return 0;
}
";
    fs::write(dir.join("main.c"), c_program).unwrap();
    let mut cc_args = vec!["main.c", "libmathlib.a", "-o", "c_program"];
    if cfg!(target_os = "linux") {
        cc_args.extend(["-lpthread", "-ldl", "-lm"]); // from native-static-libs
    }
    run(&dir, "cc", &cc_args);
    run(&dir, "./c_program", &[]);

    // A static library is copied in, so the program runs without it.
    fs::remove_file(dir.join("libmathlib.a")).unwrap();
    println!("(deleted libmathlib.a)");
    run(&dir, "./c_program", &[]);

    // A cdylib is a shared library: one file that many programs can load.
    run(&dir, "rustc", &["--edition", "2024", "--crate-type=cdylib", "-O", "mathlib.rs"]);
    run(&dir, "ls", &[]);

    fs::remove_dir_all(&dir).unwrap();
}

// TRY IT: add a function `multiply` to the library, declare it in main.c, and
// call it from C.
