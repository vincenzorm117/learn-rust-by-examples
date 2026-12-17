// 238: Cursor: a reader and writer in memory
//
// io::Cursor wraps bytes (a Vec<u8>, or a slice) and remembers a position,
// like an open file. Reading and writing happen at the position and move it
// forward. The Seek trait moves the position, for files as well.
//
// Run: ./run 238

use std::io::{self, Cursor, Read, Seek, SeekFrom, Write};

fn main() -> io::Result<()> {
    let mut cursor = Cursor::new(Vec::new());
    cursor.write_all(b"Hello, world!")?;
    println!("position {}", cursor.position());

    // Back to the start, to read what was written.
    cursor.seek(SeekFrom::Start(0))?;
    let mut first = [0; 5];
    cursor.read_exact(&mut first)?;
    println!("{:?}, now at {}", String::from_utf8_lossy(&first), cursor.position());

    // Overwrite in the middle: writing replaces bytes, it does not insert.
    cursor.seek(SeekFrom::Start(7))?;
    cursor.write_all(b"Rust!")?;
    println!("{:?}", String::from_utf8_lossy(cursor.get_ref()));

    // Seek relative to the end, or to where we are.
    cursor.seek(SeekFrom::End(-1))?;
    cursor.write_all(b"?!")?; // writing past the end makes it longer
    cursor.seek(SeekFrom::Current(-6))?;
    let mut rest = String::new();
    cursor.read_to_string(&mut rest)?;
    println!("{rest:?}");

    // Seeking before the start is an error.
    println!("{:?}", cursor.seek(SeekFrom::Current(-100)).map_err(|error| error.kind()));

    let bytes: Vec<u8> = cursor.into_inner();
    println!("{} bytes", bytes.len());

    // Reading numbers from binary data: 2 bytes, then 4, little-endian.
    let mut data = Cursor::new([0x01, 0x00, 0x10, 0x27, 0x00, 0x00]);
    let mut two = [0; 2];
    let mut four = [0; 4];
    data.read_exact(&mut two)?;
    data.read_exact(&mut four)?;
    println!("{} {}", u16::from_le_bytes(two), u32::from_le_bytes(four));
    Ok(())
}

// TRY IT: write the numbers 1 to 5 as u32 big-endian bytes into a Cursor,
// then seek back and read the third one.
