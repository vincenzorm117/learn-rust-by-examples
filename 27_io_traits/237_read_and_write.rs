// 237: The Read and Write traits
//
// Files, stdin, network connections and byte slices all implement
// std::io::Read, and files, stdout and Vec<u8> implement std::io::Write. A
// function that takes `impl Read` or `impl Write` therefore works with any of
// them, which also makes it easy to test with bytes in memory.
//
// read fills a buffer and answers how many bytes it got, 0 meaning the end.
// It may get fewer than asked, so read_exact, read_to_end and read_to_string
// are often easier. Likewise write may write only part: use write_all.
//
// Run: ./run 237

use std::io::{self, Read, Write};

// Works with a file, stdin, a network stream, or bytes.
fn shout(mut input: impl Read, mut output: impl Write) -> io::Result<()> {
    let mut text = String::new();
    input.read_to_string(&mut text)?;
    output.write_all(text.to_uppercase().as_bytes())?;
    Ok(())
}

fn main() -> io::Result<()> {
    // &[u8] implements Read: reading takes bytes off the front.
    let mut bytes: &[u8] = b"hello, world";
    let mut buffer = [0; 5];
    let count = bytes.read(&mut buffer)?;
    println!("{count} {:?} {:?}", std::str::from_utf8(&buffer).unwrap(), std::str::from_utf8(bytes).unwrap());

    // Vec<u8> implements Write: writing appends.
    let mut output = Vec::new();
    output.write_all(b"one ")?;
    let (number, word) = (2, "three");
    write!(output, "{number} {word}")?; // write! works on any Write
    println!("{:?}", String::from_utf8(output).unwrap());

    // The same function, with bytes, and then with real stdout.
    let mut captured = Vec::new();
    shout("quiet please".as_bytes(), &mut captured)?;
    println!("{}", String::from_utf8_lossy(&captured));
    shout("straight to stdout\n".as_bytes(), io::stdout())?;

    // read_exact fails if there are not enough bytes.
    let mut short: &[u8] = b"abc";
    let mut four = [0; 4];
    println!("{:?}", short.read_exact(&mut four).map_err(|error| error.kind()));

    // Writers buffer: flush makes sure everything has gone out.
    io::stdout().flush()?;
    Ok(())
}

// TRY IT: write `fn count_words(input: impl Read) -> io::Result<usize>` and
// call it with a byte string and with io::stdin() (type, then Ctrl-D).
