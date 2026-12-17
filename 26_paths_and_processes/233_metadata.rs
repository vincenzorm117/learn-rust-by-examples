// 233: Facts about files
//
// fs::metadata answers questions about a file without opening it: its size,
// whether it is a folder, when it changed, and whether it is read-only.
// symlink_metadata does the same for a symbolic link itself, rather than
// what it points to. canonicalize turns a path into an absolute one, with
// links and `..` resolved.
//
// Run: ./run 233

use std::fs;
use std::io;
use std::path::Path;
use std::time::SystemTime;

fn main() -> io::Result<()> {
    let meta = fs::metadata("Cargo.toml")?;
    println!("is a file: {}, is a folder: {}", meta.is_file(), meta.is_dir());
    println!("{} bytes", meta.len());
    let age = SystemTime::now().duration_since(meta.modified()?).unwrap_or_default();
    println!("changed {} hours ago", age.as_secs() / 3600);
    println!("read-only: {}", meta.permissions().readonly());

    println!("{}", fs::canonicalize("src/../Cargo.toml").is_ok()); // no src folder
    println!("{}", fs::canonicalize("01_printing/../Cargo.toml")?.display());

    // exists() hides errors such as "permission denied" as false.
    // try_exists answers with a Result instead.
    println!("{} {:?}", Path::new("Cargo.toml").exists(), Path::new("nothing.here").try_exists());

    // Unix permission bits, through an extension trait.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        println!("mode: {:o}", meta.permissions().mode() & 0o777);
        println!("run: {:o}", fs::metadata("run")?.permissions().mode() & 0o777);
    }

    // Making a file read-only, and seeing writes fail.
    let path = std::env::temp_dir().join(format!("lesson-233-{}", std::process::id()));
    fs::write(&path, "draft")?;
    let mut permissions = fs::metadata(&path)?.permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions)?;
    println!("{:?}", fs::write(&path, "changed").map_err(|error| error.kind()));
    fs::remove_file(&path)?; // removing is allowed: that changes the folder

    Ok(())
}

// TRY IT: find the largest file in the current folder (not in subfolders).
