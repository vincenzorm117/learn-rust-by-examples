// 220: Profiles: debug, release and your own
//
// A profile is a set of compiler settings. `cargo build` uses `dev` (fast to
// build, slow to run, with debug checks), and `cargo build --release` uses
// `release`. You can change both in the workspace's Cargo.toml, and add your
// own with `inherits`, then pick it with `--profile NAME`.
//
// Important settings: opt-level (0-3, or "s" and "z" for size), lto
// (optimise across crates), codegen-units (fewer is slower to build but
// better), panic = "abort" (no unwinding) and strip (no symbol names).
//
// Run: ./run 220

use std::path::Path;
use std::process::Command;

fn cargo(dir: &Path, target: &Path, args: &[&str]) {
    println!("$ cargo {}", args.join(" "));
    let status = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string()))
        .args(args)
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", target)
        .status()
        .expect("could not start cargo");
    assert!(status.success());
}

fn main() {
    let demo = Path::new(env!("CARGO_MANIFEST_DIR")).join("24_cargo_and_tooling/demo");
    let target = std::env::temp_dir().join(format!("lesson-220-{}", std::process::id()));

    // The profiles, as the demo's Cargo.toml defines them.
    let manifest = std::fs::read_to_string(demo.join("Cargo.toml")).unwrap();
    let start = manifest.find("[profile.release]").unwrap();
    println!("{}", &manifest[start..]);

    println!("$ cd 24_cargo_and_tooling/demo");
    let builds = [("dev", "debug", &["build", "-q", "-p", "app"][..]),
        ("release", "release", &["build", "-q", "-p", "app", "--release"][..]),
        ("small", "small", &["build", "-q", "-p", "app", "--profile", "small"][..])];
    for (_, _, args) in &builds {
        cargo(&demo, &target, args);
    }

    println!();
    for (profile, folder, _) in builds {
        // Each profile has its own folder in target. The app prints the
        // PROFILE that its build script saw, which is only ever debug or
        // release: a custom profile reports the one it inherits from.
        let program = target.join(folder).join("app");
        let size = std::fs::metadata(&program).unwrap().len();
        let output = Command::new(&program).output().unwrap();
        let line = String::from_utf8_lossy(&output.stdout).lines().nth(4).unwrap_or("").to_string();
        println!("{profile:>8}: target/{folder}/app is {size:>8} bytes, and says: {line}");
    }

    std::fs::remove_dir_all(&target).unwrap();
}

// TRY IT: add `debug = true` to [profile.release], so that release programs
// can be debugged. How much bigger does it get?
