// 217: Dynamic linking
//
// With a shared library (a cdylib), the linker only writes down the library's
// name in the program. The code is loaded each time the program starts, by
// the dynamic loader (dyld on macOS, ld.so on Linux). That means:
//
// - the library must be found at run time, not only at build time
// - you can replace the library without rebuilding the program
// - several programs share one copy on disk and in memory
//
// `otool -L` (macOS) or `ldd` (Linux) lists the libraries a program needs.
// On macOS, a library also carries its "install name": the path programs
// will look for it at. @rpath/NAME means "search the folders the program
// lists as its rpaths".
// Rust also has --crate-type=dylib, but its interface changes with every
// compiler version, so in practice shared libraries are cdylibs with a C
// interface, even between two Rust programs.
//
// This lesson fails on purpose once, to show what a missing library looks
// like.
//
// Run: ./run 217

use std::fs;
use std::path::Path;
use std::process::Command;

fn run(dir: &Path, program: &str, args: &[&str], env: &[(&str, &str)]) {
    let prefix: String = env.iter().map(|(name, value)| format!("{name}={value} ")).collect();
    println!("$ {prefix}{}", [&[program], args].concat().join(" "));
    let output = Command::new(program)
        .args(args)
        .envs(env.iter().copied())
        .current_dir(dir)
        .output()
        .unwrap_or_else(|error| panic!("could not start {program}: {error}"));
    print!("{}", String::from_utf8_lossy(&output.stdout));
    print!("{}", String::from_utf8_lossy(&output.stderr));
    if !output.status.success() {
        println!("(failed: {})", output.status);
    }
}

const MACOS: bool = cfg!(target_os = "macos");

fn build_library(dir: &Path, operation: &str) {
    let source = format!(
        "#[unsafe(no_mangle)]
pub extern \"C\" fn combine(a: i32, b: i32) -> i32 {{
    a {operation} b
}}
"
    );
    fs::write(dir.join("mathlib.rs"), source).unwrap();
    let mut args = vec!["--edition", "2024", "--crate-type=cdylib", "mathlib.rs"];
    if MACOS {
        args.extend(["-C", "link-arg=-Wl,-install_name,@rpath/libmathlib.dylib"]);
    }
    run(dir, "rustc", &args, &[]);
}

fn main() {
    if !cfg!(unix) {
        println!("This lesson needs macOS or Linux.");
        return;
    }
    let dir = std::env::temp_dir().join(format!("lesson-217-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    build_library(&dir, "+");

    // #[link] names the library; -L says where to look while linking.
    let program = "#[link(name = \"mathlib\")]
unsafe extern \"C\" {
    safe fn combine(a: i32, b: i32) -> i32;
}

fn main() {
    println!(\"combine(6, 7) = {}\", combine(6, 7));
}
";
    fs::write(dir.join("main.rs"), program).unwrap();
    run(&dir, "rustc", &["--edition", "2024", "main.rs", "-L", "."], &[]);

    let (inspect, search_path) = if MACOS { ("otool", "DYLD_LIBRARY_PATH") } else { ("ldd", "LD_LIBRARY_PATH") };
    let inspect_args: &[&str] = if MACOS { &["-L", "main"] } else { &["main"] };
    run(&dir, inspect, inspect_args, &[]);

    // The loader does not look in the current folder, so this fails.
    run(&dir, "./main", &[], &[]);

    // Fix 1: tell the loader where to look, for this run only.
    run(&dir, "./main", &[], &[(search_path, ".")]);

    // Fix 2: store a search path (an rpath) in the program itself.
    // @executable_path and $ORIGIN mean "the folder the program is in".
    let rpath = if MACOS { "-Wl,-rpath,@executable_path" } else { "-Wl,-rpath,$ORIGIN" };
    let link_arg = format!("link-arg={rpath}");
    run(&dir, "rustc", &["--edition", "2024", "main.rs", "-L", ".", "-C", &link_arg], &[]);
    run(&dir, "./main", &[], &[]);

    // Replace the library, without rebuilding main.
    build_library(&dir, "*");
    run(&dir, "./main", &[], &[]);

    fs::remove_dir_all(&dir).unwrap();
}

// TRY IT: run `otool -L` (or `ldd`) on a lesson in target/debug. Which shared
// libraries does even a hello-world program use?
