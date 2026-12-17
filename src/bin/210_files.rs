// 210: Reading and writing files
//
// `fs::write` and `fs::read_to_string` handle whole files in one call. For
// large files, read line by line through a `BufReader`. Files close themselves
// when dropped.
//
// Run: ./run 210

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};

fn main() -> io::Result<()> {
    let name = format!("rust-lesson-{}.txt", std::process::id());
    let path = std::env::temp_dir().join(name);

    fs::write(&path, "first\nsecond\n")?; // creates or overwrites

    let mut file = OpenOptions::new().append(true).open(&path)?;
    writeln!(file, "third")?;
    drop(file);

    print!("{}", fs::read_to_string(&path)?);

    for (i, line) in BufReader::new(File::open(&path)?).lines().enumerate() {
        println!("{}: {}", i + 1, line?);
    }

    fs::remove_file(&path)?;

    // The kind of error tells you what went wrong.
    if let Err(error) = fs::read_to_string(&path) {
        println!("{:?}: {error}", error.kind());
    }
    Ok(())
}

// TRY IT: write a program that counts the lines and words of a file named on
// the command line.
