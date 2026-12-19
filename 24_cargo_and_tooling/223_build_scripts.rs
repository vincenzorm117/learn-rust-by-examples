// 223: Build scripts
//
// A file named build.rs next to Cargo.toml is a build script: Cargo compiles
// and runs it before compiling the package. It is used to generate code, to
// compile C or C++ code, and to find system libraries. It talks to Cargo by
// printing lines such as `cargo::rustc-link-lib=static=answer`.
//
// The demo app's build.rs generates a constant, and compiles a C function
// that main.rs then calls through extern "C" (lesson 206).
//
// Run: ./run 223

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
    for line in String::from_utf8_lossy(&output.stderr).lines() {
        // Show what the build script printed, and Cargo's own steps.
        if line.contains("warning") || line.trim_start().starts_with("Compiling") || line.trim_start().starts_with("Running") {
            println!("{}", line.replace(&target_text, "target"));
        }
    }
}

fn main() {
    let demo = Path::new(env!("CARGO_MANIFEST_DIR")).join("24_cargo_and_tooling/demo");
    let target = std::env::temp_dir().join(format!("lesson-223-{}", std::process::id()));

    let script = std::fs::read_to_string(demo.join("app/build.rs")).unwrap();
    println!("--- app/build.rs\n{script}");

    println!("$ cd 24_cargo_and_tooling/demo");
    cargo(&demo, &target, &["build", "-p", "app"]);
    // Nothing changed, so nothing is compiled and the build script does not
    // run again. Cargo only repeats the warning it printed last time.
    cargo(&demo, &target, &["build", "-p", "app"]);
    cargo(&demo, &target, &["run", "-q", "-p", "app", "--release"]);

    // What the script left in its OUT_DIR.
    let build = target.join("debug/build");
    for entry in std::fs::read_dir(&build).unwrap() {
        let out = entry.unwrap().path().join("out");
        if out.join("generated.rs").exists() {
            let mut files: Vec<String> = std::fs::read_dir(&out)
                .unwrap()
                .map(|file| file.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            files.sort();
            println!("\nOUT_DIR holds {files:?}");
            println!("generated.rs: {}", std::fs::read_to_string(out.join("generated.rs")).unwrap().trim());
        }
    }

    let _ = std::fs::remove_dir_all(&target);
}

// TRY IT: change c/answer.c to return another number and run the app again.
// The rerun-if-changed line makes Cargo notice.
