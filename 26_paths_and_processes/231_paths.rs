// 231: Path and PathBuf
//
// Paths are not strings: on Unix they may hold any bytes, and on Windows
// they use \ as a separator. Path is a borrowed path, like &str, and PathBuf
// is an owned one you can change, like String. Their methods take paths
// apart and put them together without caring about separators.
//
// Run: ./run 231

use std::path::{Path, PathBuf};

fn main() {
    let path = Path::new("/home/ada/notes/todo.txt");
    println!("{:?}", path.parent());
    println!("{:?}", path.file_name());
    println!("{:?}", path.file_stem()); // the name without the extension
    println!("{:?}", path.extension());
    println!("{}", path.is_absolute());
    println!("{:?}", path.with_extension("md"));

    // A path is a list of components.
    let parts: Vec<_> = path.components().collect();
    println!("{parts:?}");

    // join puts the separator in for you.
    let mut built = PathBuf::from("/home/ada");
    built.push("notes");
    built.push("2026");
    built.set_file_name("2027"); // replaces the last part
    println!("{}", built.display());
    println!("{}", Path::new("projects").join("rust").join("main.rs").display());

    // Joining an absolute path replaces everything before it! clippy warns
    // about this, since it is rarely what you mean; here it is on purpose.
    #[allow(clippy::join_absolute_paths)]
    let replaced = Path::new("/home/ada").join("/etc/hosts");
    println!("{}", replaced.display());

    // Printing needs .display(), because a path may not be valid UTF-8, and
    // to_str answers None in that case.
    println!("{:?}", path.to_str());
    // println!("{path}"); // ERROR E0277: `Path` doesn't implement `std::fmt::Display`

    // Paths compare by component, not by text.
    println!("{}", Path::new("a/b") == Path::new("a//b/"));
    println!("{}", path.starts_with("/home"));
    println!("{}", path.starts_with("/ho")); // only whole components
    println!("{:?}", path.strip_prefix("/home/ada"));
}

// TRY IT: write a function that answers "notes (2).txt" for "notes.txt",
// using file_stem, extension and set_file_name.
