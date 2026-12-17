// 234: The program's environment
//
// Every program starts with a set of environment variables, such as HOME and
// PATH, and a current folder that relative paths start from. std::env reads
// them. Children started with Command (lesson 235) get a copy.
//
// Changing an environment variable with set_var is `unsafe` since the 2024
// edition: other threads could be reading the environment at that moment,
// which C code does not protect against. Prefer passing values around, or
// setting them only for a child process.
//
// Run: ./run 234
// Also try: GREETING=hi ./run 234

use std::env;

fn main() {
    // var answers Err if it is not set, or is not valid UTF-8.
    match env::var("HOME") {
        Ok(home) => println!("HOME is {home}"),
        Err(error) => println!("no HOME: {error}"),
    }
    println!("{:?}", env::var("GREETING"));
    let greeting = env::var("GREETING").unwrap_or_else(|_| "hello".to_string());
    println!("{greeting}");

    // PATH holds the folders that programs are searched in.
    let path = env::var_os("PATH").unwrap_or_default();
    for folder in env::split_paths(&path).take(3) {
        println!("in PATH: {}", folder.display());
    }

    // Cargo sets variables for the programs it runs.
    let mut cargo_vars: Vec<String> = env::vars().map(|(name, _)| name).filter(|name| name.starts_with("CARGO_PKG_")).collect();
    cargo_vars.sort();
    println!("{cargo_vars:?}");

    println!("{}", env::current_dir().unwrap().display());
    env::set_current_dir("01_printing").unwrap();
    println!("{}", env::current_dir().unwrap().display());
    println!("{}", std::path::Path::new("001_hello_world.rs").exists());

    println!("{}", env::temp_dir().display());
    println!("{} on {}", env::consts::OS, env::consts::ARCH);

    // SAFETY: no other thread is running yet.
    unsafe { env::set_var("GREETING", "changed") };
    println!("{:?}", env::var("GREETING"));
}

// TRY IT: read a NAME variable, and print an error and exit with code 2
// (lesson 211) if it is missing.
