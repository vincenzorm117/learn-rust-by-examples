// Quiz 26: Paths and processes (lessons 231-236)
//
// Replace each todo!() with your own code, then run: ./quiz 26
// Check just one challenge, such as number 3: ./quiz 26 3
// Worked answers: quiz_answers.rs, next to this file
//
// The tests work in a temporary folder and run small Unix programs, such as
// sort and echo, so this quiz needs macOS or Linux.

#![allow(unused)]

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

// 1. The name for a copy of a file: "notes.txt" becomes "notes (copy).txt"
// in the same folder, and a file without an extension, such as "Makefile",
// becomes "Makefile (copy)". (Lesson 231)
fn copy_name(path: &Path) -> PathBuf {
    todo!()
}

// 2. Tidy a path without looking at the disk: leave out "." parts, and let
// ".." remove the part before it. A ".." at the start of a relative path
// stays, and one right after the root is dropped. Use components(). (Lesson
// 231)
fn tidy(path: &Path) -> PathBuf {
    todo!()
}

// 3. The paths of every file below `dir` that has the given extension, also
// in subfolders, relative to `dir`, and sorted. (Lesson 232)
fn find_files(dir: &Path, extension: &str) -> io::Result<Vec<PathBuf>> {
    todo!()
}

// 4. The total size in bytes of all files below `dir`, also in subfolders.
// (Lessons 232 and 233)
fn total_size(dir: &Path) -> io::Result<u64> {
    todo!()
}

// 5. Read a port number from the environment variable `name`. The errors
// are exactly "PORT is not set" and "PORT is not a port number: abc" (with
// the variable's real name and value). (Lesson 234)
fn port_from_env(name: &str) -> Result<u16, String> {
    todo!()
}

// 6. Run a program and answer with what it printed, without the newline at
// the end. If it fails, answer Err with what it printed to stderr, also
// trimmed. If it cannot start, answer Err("cannot run NAME"). (Lesson 235)
fn run_program(program: &str, args: &[&str]) -> Result<String, String> {
    todo!()
}

// 7. Start a program, write `input` to its stdin, and answer with everything
// it printed to stdout. (Lesson 236)
fn pipe_through(program: &str, args: &[&str], input: &str) -> io::Result<String> {
    todo!()
}

// 8. Find a program the way a shell does: the first folder in PATH that has
// a file with that name. Answer its full path, or None. (Lessons 233 and 234)
fn which(program: &str) -> Option<PathBuf> {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

// A fresh folder for one test, holding the given files.
fn folder(test: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("quiz-26-{}-{test}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for (path, contents) in files {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }
    dir
}

#[test]
fn c01_copy_name() {
    assert_eq!(copy_name(Path::new("notes.txt")), Path::new("notes (copy).txt"));
    assert_eq!(copy_name(Path::new("/home/ada/photo.jpg")), Path::new("/home/ada/photo (copy).jpg"));
    assert_eq!(copy_name(Path::new("src/Makefile")), Path::new("src/Makefile (copy)"));
    assert_eq!(copy_name(Path::new("archive.tar.gz")), Path::new("archive.tar (copy).gz"));
}

#[test]
fn c02_tidy() {
    assert_eq!(tidy(Path::new("a/./b/../c")), Path::new("a/c"));
    assert_eq!(tidy(Path::new("/usr/local/../bin/")), Path::new("/usr/bin"));
    assert_eq!(tidy(Path::new("../x/../../y")), Path::new("../../y"));
    assert_eq!(tidy(Path::new("/../etc")), Path::new("/etc"));
    assert_eq!(tidy(Path::new("a/..")), Path::new(""));
}

#[test]
fn c03_find_files() {
    let dir = folder(
        "c03",
        &[("main.rs", ""), ("notes.md", ""), ("src/lib.rs", ""), ("src/deep/er/x.rs", ""), ("src/data.json", "")],
    );
    let found = find_files(&dir, "rs").unwrap();
    assert_eq!(found, [Path::new("main.rs"), Path::new("src/deep/er/x.rs"), Path::new("src/lib.rs")]);
    assert!(find_files(&dir, "txt").unwrap().is_empty());
    assert!(find_files(&dir.join("missing"), "rs").is_err());
}

#[test]
fn c04_total_size() {
    let dir = folder("c04", &[("a.txt", "12345"), ("sub/b.txt", "123"), ("sub/deeper/c.txt", "12")]);
    fs::create_dir_all(dir.join("empty")).unwrap();
    assert_eq!(total_size(&dir).unwrap(), 10);
    assert_eq!(total_size(&dir.join("empty")).unwrap(), 0);
}

#[test]
fn c05_port_from_env() {
    // SAFETY: each test uses its own names, and nothing else reads them.
    unsafe {
        std::env::set_var("QUIZ26_GOOD_PORT", "8080");
        std::env::set_var("QUIZ26_BAD_PORT", "abc");
        std::env::set_var("QUIZ26_BIG_PORT", "70000");
    }
    assert_eq!(port_from_env("QUIZ26_GOOD_PORT"), Ok(8080));
    assert_eq!(port_from_env("QUIZ26_BAD_PORT"), Err("QUIZ26_BAD_PORT is not a port number: abc".to_string()));
    assert_eq!(port_from_env("QUIZ26_BIG_PORT"), Err("QUIZ26_BIG_PORT is not a port number: 70000".to_string()));
    assert_eq!(port_from_env("QUIZ26_NO_PORT"), Err("QUIZ26_NO_PORT is not set".to_string()));
}

#[test]
fn c06_run_program() {
    assert_eq!(run_program("echo", &["hi", "there"]), Ok("hi there".to_string()));
    assert_eq!(run_program("sh", &["-c", "echo oops >&2; exit 3"]), Err("oops".to_string()));
    assert_eq!(run_program("no-such-program-26", &[]), Err("cannot run no-such-program-26".to_string()));
}

#[test]
fn c07_pipe_through() {
    assert_eq!(pipe_through("sort", &[], "b\nc\na\n").unwrap(), "a\nb\nc\n");
    assert_eq!(pipe_through("tr", &["a-z", "A-Z"], "loud").unwrap(), "LOUD");
    // Large input: write and read must not wait for each other forever.
    let big = "word\n".repeat(200_000);
    assert_eq!(pipe_through("cat", &[], &big).unwrap().len(), big.len());
}

#[test]
fn c08_which() {
    let sh = which("sh").expect("sh is always there");
    assert!(sh.is_absolute() && sh.ends_with("sh"), "{}", sh.display());
    assert!(sh.is_file());
    assert_eq!(which("no-such-program-26"), None);
}
