// A build script: Cargo compiles and runs this before compiling the package
// itself (lesson 223). It talks to Cargo by printing lines that start with
// "cargo::". Here it does two common jobs: it generates Rust code, and it
// builds a C file into a static library with the system's C compiler.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    // OUT_DIR is a folder for files that a build script makes.
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    // 1. Generate code: a constant that main.rs pulls in with include!.
    let profile = env::var("PROFILE").unwrap(); // "debug" or "release"
    let code = format!("pub const BUILT_WITH_PROFILE: &str = {profile:?};\n");
    std::fs::write(out.join("generated.rs"), code).unwrap();

    // 2. Compile c/answer.c into libanswer.a. Real projects use the `cc`
    // crate for this, which knows every platform's compiler flags.
    let compiler = env::var("CC").unwrap_or_else(|_| "cc".to_string());
    let object = out.join("answer.o");
    let ok = Command::new(&compiler).args(["-c", "c/answer.c", "-o"]).arg(&object).status().unwrap();
    assert!(ok.success(), "{compiler} failed");
    let ok = Command::new("ar").arg("rcs").arg(out.join("libanswer.a")).arg(&object).status().unwrap();
    assert!(ok.success(), "ar failed");

    // Tell Cargo where the library is, and to link it.
    println!("cargo::rustc-link-search=native={}", out.display());
    println!("cargo::rustc-link-lib=static=answer");
    // Run this script again only if these files change.
    println!("cargo::rerun-if-changed=c/answer.c");
    println!("cargo::rerun-if-changed=build.rs");
    // A message that Cargo shows while building.
    println!("cargo::warning=build.rs ran for the {profile} profile");
}
