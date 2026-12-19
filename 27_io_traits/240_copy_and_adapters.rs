// 240: Copying, and combining readers
//
// io::copy moves everything from a reader to a writer. Readers can be
// combined: take(n) stops after n bytes, and chain continues with a second
// reader when the first one ends. io::empty, io::sink and io::repeat are a
// reader with nothing in it, a writer that throws everything away, and an
// endless reader of one byte.
//
// Run: ./run 240

use std::fs::File;
use std::io::{self, Read};

fn main() -> io::Result<()> {
    // Copy a file to stdout: what `cat` does.
    let file = File::open("27_io_traits/240_copy_and_adapters.rs")?;
    let copied = io::copy(&mut file.take(70), &mut io::stdout())?;
    println!("\n({copied} bytes)");

    // chain: one reader after another.
    let header: &[u8] = b"<header> ";
    let body: &[u8] = b"<body> ";
    let mut text = String::new();
    header.chain(body).chain(&b"<footer>"[..]).read_to_string(&mut text)?;
    println!("{text}");

    // repeat + take: a fixed number of a byte.
    let mut stars = String::new();
    io::repeat(b'*').take(10).read_to_string(&mut stars)?;
    println!("{stars}");

    // Counting bytes without keeping them.
    let size = io::copy(&mut File::open("Cargo.toml")?, &mut io::sink())?;
    println!("Cargo.toml has {size} bytes");

    let mut nothing = String::new();
    io::empty().read_to_string(&mut nothing)?;
    println!("{nothing:?}");

    // Any Read has a bytes() iterator (slow without a BufReader).
    let vowels = b"programming".bytes().filter(|b| matches!(b, Ok(b'a' | b'e' | b'i' | b'o' | b'u'))).count();
    println!("{vowels} vowels");
    Ok(())
}

// TRY IT: copy stdin to a file and to stdout at the same time. (Hint: read
// into a buffer in a loop, and write_all each piece twice.)
