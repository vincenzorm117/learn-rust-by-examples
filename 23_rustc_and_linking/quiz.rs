// Quiz 23: rustc and linking (lessons 213-218)
//
// Replace each todo!() with your own code, then run: ./quiz 23
// Check just one challenge, such as number 3: ./quiz 23 3
// Worked answers: quiz_answers.rs, next to this file
//
// The tests really run rustc, cc and your programs in a temporary folder, so
// an answer is right only if the tools accept it. Challenges 5, 6 and 8 need
// macOS or Linux.

#![allow(unused)]

// 1. Arguments for rustc that compile app.rs with the 2024 edition, with
// optimisation, into a program named app_fast. (Lesson 213)
fn optimised_build_args() -> Vec<&'static str> {
    todo!()
}

// 2. Arguments that compile shapes.rs into a Rust library, libshapes.rlib.
// (Lesson 215)
fn rlib_args() -> Vec<&'static str> {
    todo!()
}

// 3. Arguments that compile main.rs, which calls shapes::area, into a program
// named main, using the library from challenge 2. The test deletes the
// library before it runs main. (Lesson 215)
fn link_rlib_args() -> Vec<&'static str> {
    todo!()
}

// 4. The file name that rustc gives a library, for a crate type ("rlib",
// "staticlib" or "cdylib") and an operating system ("macos", "linux" or
// "windows"). On Windows, a staticlib is NAME.lib, a cdylib is NAME.dll, and
// an rlib is the same everywhere. (Lessons 215-217)
fn library_file_name(crate_name: &str, kind: &str, os: &str) -> String {
    todo!()
}

// 5. The source code of a library with a function `triple` that C can call
// as `int triple(int)`. The test builds it as a staticlib and links it into a
// C program. (Lesson 216)
fn triple_source() -> &'static str {
    todo!()
}

// 6. Arguments that compile main.rs, which uses #[link(name = "mathlib")],
// against libmathlib in the current folder, so that main finds the library
// next to itself when it runs, wherever it is run from. Use cfg! for the
// difference between macOS and Linux. (Lesson 217)
fn rpath_link_args() -> Vec<String> {
    todo!()
}

// 7. Read the output of `otool -L program`, and answer with the paths of the
// libraries in it. The first line names the program itself, and each further
// line is a tab, a path, and a version in brackets. (Lesson 217)
fn linked_libraries(otool_output: &str) -> Vec<String> {
    todo!()
}

// 8. A safe plugin type around dlopen. `open` answers Err with dlerror's
// message if the file cannot be opened. `call` looks up a function of type
// extern "C" fn(i32) -> i32 and calls it, or answers None if there is no such
// name. Dropping the plugin closes it. (Lesson 218)
#[cfg(unix)]
use std::ffi::{CStr, CString, c_char, c_int, c_void};

#[cfg(unix)]
unsafe extern "C" {
    fn dlopen(path: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> c_int;
    fn dlerror() -> *const c_char;
}
#[cfg(unix)]
const RTLD_NOW: c_int = 2;

#[cfg(unix)]
struct Plugin {
    handle: *mut c_void,
}

#[cfg(unix)]
impl Plugin {
    fn open(path: &str) -> Result<Plugin, String> {
        todo!()
    }

    fn call(&self, name: &str, x: i32) -> Option<i32> {
        todo!()
    }
}

#[cfg(unix)]
impl Drop for Plugin {
    fn drop(&mut self) {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

use std::path::{Path, PathBuf};
use std::process::Command;

// A fresh, empty folder for one test.
fn folder(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("quiz-23-{}-{test}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

// Runs a tool in `dir` and fails the test, showing its errors, if it fails.
fn tool<S: AsRef<str>>(dir: &Path, program: &str, args: &[S]) {
    let args: Vec<&str> = args.iter().map(|a| a.as_ref()).collect();
    let output = Command::new(program).args(&args).current_dir(dir).output().unwrap();
    assert!(
        output.status.success(),
        "{program} {} failed:\n{}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
}

// Runs a program that was built in `dir` and answers with what it printed.
fn output_of(dir: &Path, program: &str) -> String {
    let output = Command::new(dir.join(program)).current_dir(dir).output().unwrap();
    assert!(output.status.success(), "{program} failed: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

#[test]
fn c01_optimised_build() {
    let dir = folder("c01");
    std::fs::write(dir.join("app.rs"), "fn main() { println!(\"{}\", cfg!(debug_assertions)); }").unwrap();
    tool(&dir, "rustc", &optimised_build_args());
    assert_eq!(output_of(&dir, "app_fast"), "false", "debug assertions are on: not optimised");
}

#[test]
fn c02_rlib() {
    let dir = folder("c02");
    std::fs::write(dir.join("shapes.rs"), "pub fn area(w: u32, h: u32) -> u32 { w * h }").unwrap();
    tool(&dir, "rustc", &rlib_args());
    assert!(dir.join("libshapes.rlib").exists(), "no libshapes.rlib");
}

#[test]
fn c03_link_rlib() {
    let dir = folder("c03");
    std::fs::write(dir.join("shapes.rs"), "pub fn area(w: u32, h: u32) -> u32 { w * h }").unwrap();
    std::fs::write(dir.join("main.rs"), "fn main() { println!(\"{}\", shapes::area(3, 4)); }").unwrap();
    tool(&dir, "rustc", &["--edition", "2024", "--crate-type=rlib", "shapes.rs"]);
    tool(&dir, "rustc", &link_rlib_args());
    std::fs::remove_file(dir.join("libshapes.rlib")).unwrap();
    assert_eq!(output_of(&dir, "main"), "12");
}

#[test]
fn c04_library_file_name() {
    assert_eq!(library_file_name("shapes", "rlib", "linux"), "libshapes.rlib");
    assert_eq!(library_file_name("shapes", "rlib", "windows"), "libshapes.rlib");
    assert_eq!(library_file_name("math", "staticlib", "macos"), "libmath.a");
    assert_eq!(library_file_name("math", "staticlib", "linux"), "libmath.a");
    assert_eq!(library_file_name("math", "staticlib", "windows"), "math.lib");
    assert_eq!(library_file_name("math", "cdylib", "macos"), "libmath.dylib");
    assert_eq!(library_file_name("math", "cdylib", "linux"), "libmath.so");
    assert_eq!(library_file_name("math", "cdylib", "windows"), "math.dll");
}

#[cfg(unix)]
#[test]
fn c05_triple_for_c() {
    let dir = folder("c05");
    std::fs::write(dir.join("triple.rs"), triple_source()).unwrap();
    std::fs::write(
        dir.join("main.c"),
        "#include <stdio.h>\nint triple(int);\nint main(void) { printf(\"%d\\n\", triple(7)); return 0; }\n",
    )
    .unwrap();
    tool(&dir, "rustc", &["--edition", "2024", "--crate-type=staticlib", "triple.rs"]);
    let mut cc = vec!["main.c", "libtriple.a", "-o", "main"];
    if cfg!(target_os = "linux") {
        cc.extend(["-lpthread", "-ldl", "-lm"]);
    }
    tool(&dir, "cc", &cc);
    assert_eq!(output_of(&dir, "main"), "21");
}

#[cfg(unix)]
#[test]
fn c06_rpath() {
    let dir = folder("c06");
    std::fs::write(dir.join("mathlib.rs"), "#[unsafe(no_mangle)] pub extern \"C\" fn add(a: i32, b: i32) -> i32 { a + b }").unwrap();
    std::fs::write(
        dir.join("main.rs"),
        "#[link(name = \"mathlib\")] unsafe extern \"C\" { safe fn add(a: i32, b: i32) -> i32; } fn main() { println!(\"{}\", add(2, 3)); }",
    )
    .unwrap();
    let mut lib = vec!["--edition", "2024", "--crate-type=cdylib", "mathlib.rs"];
    if cfg!(target_os = "macos") {
        lib.extend(["-C", "link-arg=-Wl,-install_name,@rpath/libmathlib.dylib"]);
    }
    tool(&dir, "rustc", &lib);
    tool(&dir, "rustc", &rpath_link_args());
    // Run from another folder, with no search path set, so only the rpath helps.
    let output = Command::new(dir.join("main"))
        .current_dir(std::env::temp_dir())
        .env_remove("DYLD_LIBRARY_PATH")
        .env_remove("DYLD_FALLBACK_LIBRARY_PATH")
        .env_remove("LD_LIBRARY_PATH")
        .output()
        .unwrap();
    assert!(output.status.success(), "main did not find its library: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "5");
}

#[test]
fn c07_linked_libraries() {
    let sample = "main:\n\t@rpath/libmathlib.dylib (compatibility version 0.0.0, current version 0.0.0)\n\t/usr/lib/libSystem.B.dylib (compatibility version 1.0.0, current version 1351.0.0)\n";
    assert_eq!(linked_libraries(sample), ["@rpath/libmathlib.dylib", "/usr/lib/libSystem.B.dylib"]);
    assert!(linked_libraries("main:\n").is_empty());
    if cfg!(target_os = "macos") {
        let me = std::env::current_exe().unwrap();
        let output = Command::new("otool").arg("-L").arg(me).output().unwrap();
        let libraries = linked_libraries(&String::from_utf8_lossy(&output.stdout));
        assert!(libraries.iter().any(|path| path.contains("libSystem")), "{libraries:?}");
    }
}

#[cfg(unix)]
#[test]
fn c08_plugin() {
    let dir = folder("c08");
    let source = "#[unsafe(no_mangle)] pub extern \"C\" fn negate(x: i32) -> i32 { -x }
#[unsafe(no_mangle)] pub extern \"C\" fn twice(x: i32) -> i32 { x * 2 }";
    std::fs::write(dir.join("plugin.rs"), source).unwrap();
    tool(&dir, "rustc", &["--edition", "2024", "--crate-type=cdylib", "plugin.rs"]);
    let file = if cfg!(target_os = "macos") { "libplugin.dylib" } else { "libplugin.so" };
    let path = dir.join(file);

    let plugin = Plugin::open(path.to_str().unwrap()).unwrap();
    assert_eq!(plugin.call("negate", 5), Some(-5));
    assert_eq!(plugin.call("twice", 5), Some(10));
    assert_eq!(plugin.call("missing", 5), None);
    drop(plugin);

    let error = Plugin::open("/no/such/plugin").err().unwrap();
    assert!(error.contains("/no/such/plugin"), "the error should name the file: {error}");
}
