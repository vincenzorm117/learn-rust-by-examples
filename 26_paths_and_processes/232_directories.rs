// 232: Working with folders
//
// std::fs has a function for each thing you would do in a file manager:
// create_dir_all makes a folder and any missing parents, read_dir lists one,
// copy and rename move files, and remove_dir_all deletes a whole tree.
// read_dir does not go into subfolders: that takes recursion.
//
// Run: ./run 232

use std::fs;
use std::io;
use std::path::Path;

// Prints a folder and everything in it, indented by depth.
fn print_tree(dir: &Path, depth: usize) -> io::Result<()> {
    // read_dir lists in no particular order, so sort by name.
    let mut entries: Vec<fs::DirEntry> = fs::read_dir(dir)?.collect::<io::Result<_>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let name = entry.file_name();
        if entry.file_type()?.is_dir() {
            println!("{}{}/", "    ".repeat(depth), name.display());
            print_tree(&entry.path(), depth + 1)?;
        } else {
            println!("{}{}", "    ".repeat(depth), name.display());
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let root = std::env::temp_dir().join(format!("lesson-232-{}", std::process::id()));

    fs::create_dir_all(root.join("src/bin"))?;
    fs::create_dir_all(root.join("docs"))?;
    fs::write(root.join("src/main.rs"), "fn main() {}")?;
    fs::write(root.join("src/bin/tool.rs"), "fn main() {}")?;
    fs::write(root.join("docs/guide.md"), "# Guide")?;
    fs::write(root.join("README.md"), "# Project")?;

    print_tree(&root, 0)?;

    println!("---");
    fs::copy(root.join("README.md"), root.join("docs/README.md"))?;
    fs::rename(root.join("src/bin/tool.rs"), root.join("src/tool.rs"))?;
    fs::remove_dir(root.join("src/bin"))?; // only works on an empty folder
    print_tree(&root, 0)?;

    // Errors say what went wrong.
    if let Err(error) = fs::remove_dir(root.join("src")) {
        println!("---\n{:?}: {error}", error.kind());
    }

    fs::remove_dir_all(&root)?;
    println!("{}", root.exists());
    Ok(())
}

// TRY IT: change print_tree so it also prints each file's size in bytes
// (lesson 233 shows how to get it).
