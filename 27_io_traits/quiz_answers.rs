// Worked answers for quiz 27: I/O traits
//
// There is often more than one good answer. If the tests pass, yours is fine.

use std::io::{self, BufRead, Cursor, Read, Seek, SeekFrom, Write};

// 1. Count the bytes a reader holds, by reading into a buffer of 64 bytes
// again and again, without keeping them. (Lesson 237)
fn count_bytes(mut reader: impl Read) -> io::Result<usize> {
    let mut buffer = [0; 64];
    let mut total = 0;
    loop {
        match reader.read(&mut buffer)? {
            0 => return Ok(total),
            count => total += count,
        }
    }
}

// 2. Write one line per row: the name, padded with spaces to 8 characters,
// then the number, right-aligned in 5. (Lesson 237)
//
//     apples      3
//     kiwis      12
fn write_table(out: &mut impl Write, rows: &[(&str, u32)]) -> io::Result<()> {
    for (name, number) in rows {
        writeln!(out, "{name:<8}{number:>5}")?;
    }
    Ok(())
}

// 3. Change `bytes` in place, writing `new` at position `at`, using a Cursor
// and seek. Writing past the end makes it longer. (Lesson 238)
fn patch(bytes: Vec<u8>, at: u64, new: &[u8]) -> io::Result<Vec<u8>> {
    let mut cursor = Cursor::new(bytes);
    cursor.seek(SeekFrom::Start(at))?;
    cursor.write_all(new)?;
    Ok(cursor.into_inner())
}

// 4. The last line that is not empty, without its newline. (Lesson 239)
fn last_line(reader: impl BufRead) -> io::Result<Option<String>> {
    let mut last = None;
    for line in reader.lines() {
        let line = line?;
        if !line.is_empty() {
            last = Some(line);
        }
    }
    Ok(last)
}

// 5. Read records that end with ';' (the last one may not). Leave out the
// ';' and any spaces around each record, and skip empty ones. (Lesson 239)
fn records(reader: impl BufRead) -> io::Result<Vec<String>> {
    let mut found = Vec::new();
    for record in reader.split(b';') {
        let record = String::from_utf8_lossy(&record?).trim().to_string();
        if !record.is_empty() {
            found.push(record);
        }
    }
    Ok(found)
}

// 6. Copy at most `limit` bytes from the reader to the writer, and answer
// how many were copied. (Lesson 240)
fn copy_start(reader: impl Read, limit: u64, mut out: impl Write) -> io::Result<u64> {
    io::copy(&mut reader.take(limit), &mut out)
}

// 7. A writer that passes everything on, and counts the lines: the number of
// newlines written through it. (Lesson 241)
struct LineCounter<W: Write> {
    inner: W,
    lines: usize,
}

impl<W: Write> Write for LineCounter<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let written = self.inner.write(bytes)?;
        // Count only the bytes that were really passed on.
        self.lines += bytes[..written].iter().filter(|&&b| b == b'\n').count();
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

// 8. A reader that never ends: "abcdefghijklmnopqrstuvwxyz" over and over.
// (Lesson 241)
struct Alphabet {
    position: usize, // how many letters were read so far
}

impl Read for Alphabet {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        const LETTERS: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
        for byte in buffer.iter_mut() {
            *byte = LETTERS[self.position % LETTERS.len()];
            self.position += 1;
        }
        Ok(buffer.len())
    }
}
