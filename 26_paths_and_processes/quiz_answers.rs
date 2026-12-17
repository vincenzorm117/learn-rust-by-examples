// Worked answers for quiz 26: Paths and processes
//
// There is often more than one good answer. If the tests pass, yours is fine.

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

// 1. The name for a copy of a file: "notes.txt" becomes "notes (copy).txt"
// in the same folder, and a file without an extension, such as "Makefile",
// becomes "Makefile (copy)". (Lesson 231)
fn copy_name(path: &Path) -> PathBuf {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let name = match path.extension() {
        Some(extension) => format!("{stem} (copy).{}", extension.to_string_lossy()),
        None => format!("{stem} (copy)"),
    };
    path.with_file_name(name)
}

// 2. Tidy a path without looking at the disk: leave out "." parts, and let
// ".." remove the part before it. A ".." at the start of a relative path
// stays, and one right after the root is dropped. Use components(). (Lesson
// 231)
fn tidy(path: &Path) -> PathBuf {
    let mut parts: Vec<Component> = Vec::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => match parts.last() {
                Some(Component::Normal(_)) => {
                    parts.pop();
                }
                // Nothing goes above the root.
                Some(Component::RootDir | Component::Prefix(_)) => {}
                // Keep leading "..": there is nothing to remove.
                _ => parts.push(component),
            },
            other => parts.push(other),
        }
    }
    parts.iter().collect()
}

// 3. The paths of every file below `dir` that has the given extension, also
// in subfolders, relative to `dir`, and sorted. (Lesson 232)
fn find_files(dir: &Path, extension: &str) -> io::Result<Vec<PathBuf>> {
    fn walk(root: &Path, dir: &Path, extension: &str, found: &mut Vec<PathBuf>) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                walk(root, &path, extension, found)?;
            } else if path.extension().is_some_and(|e| e == extension) {
                found.push(path.strip_prefix(root).unwrap().to_path_buf());
            }
        }
        Ok(())
    }

    let mut found = Vec::new();
    walk(dir, dir, extension, &mut found)?;
    found.sort();
    Ok(found)
}

// 4. The total size in bytes of all files below `dir`, also in subfolders.
// (Lessons 232 and 233)
fn total_size(dir: &Path) -> io::Result<u64> {
    let mut total = 0;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let meta = entry.metadata()?;
        total += if meta.is_dir() { total_size(&entry.path())? } else { meta.len() };
    }
    Ok(total)
}

// 5. Read a port number from the environment variable `name`. The errors
// are exactly "PORT is not set" and "PORT is not a port number: abc" (with
// the variable's real name and value). (Lesson 234)
fn port_from_env(name: &str) -> Result<u16, String> {
    let value = std::env::var(name).map_err(|_| format!("{name} is not set"))?;
    value.parse().map_err(|_| format!("{name} is not a port number: {value}"))
}

// 6. Run a program and answer with what it printed, without the newline at
// the end. If it fails, answer Err with what it printed to stderr, also
// trimmed. If it cannot start, answer Err("cannot run NAME"). (Lesson 235)
fn run_program(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program).args(args).output().map_err(|_| format!("cannot run {program}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim_end().to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

// 7. Start a program, write `input` to its stdin, and answer with everything
// it printed to stdout. (Lesson 236)
fn pipe_through(program: &str, args: &[&str], input: &str) -> io::Result<String> {
    use std::io::Write;

    let mut child = Command::new(program).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
    let mut stdin = child.stdin.take().unwrap();
    let input = input.to_string();
    // Write from another thread: with a large input, the program's output
    // fills its pipe, and it stops reading until someone reads it. Writing
    // and reading in one thread would then wait forever.
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let output = child.wait_with_output()?;
    writer.join().unwrap()?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

// 8. Find a program the way a shell does: the first folder in PATH that has
// a file with that name. Answer its full path, or None. (Lessons 233 and 234)
fn which(program: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|folder| folder.join(program)).find(|candidate| candidate.is_file())
}
