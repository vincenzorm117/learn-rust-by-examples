// Quiz 27: I/O traits (lessons 237-241)
//
// Replace each todo!() with your own code, then run: ./quiz 27
// Check just one challenge, such as number 3: ./quiz 27 3
// Worked answers: quiz_answers.rs, next to this file

#![allow(unused)]

use std::io::{self, BufRead, Cursor, Read, Seek, SeekFrom, Write};

// 1. Count the bytes a reader holds, by reading into a buffer of 64 bytes
// again and again, without keeping them. (Lesson 237)
fn count_bytes(mut reader: impl Read) -> io::Result<usize> {
    todo!()
}

// 2. Write one line per row: the name, padded with spaces to 8 characters,
// then the number, right-aligned in 5. (Lesson 237)
//
//     apples      3
//     kiwis      12
fn write_table(out: &mut impl Write, rows: &[(&str, u32)]) -> io::Result<()> {
    todo!()
}

// 3. Change `bytes` in place, writing `new` at position `at`, using a Cursor
// and seek. Writing past the end makes it longer. (Lesson 238)
fn patch(bytes: Vec<u8>, at: u64, new: &[u8]) -> io::Result<Vec<u8>> {
    todo!()
}

// 4. The last line that is not empty, without its newline. (Lesson 239)
fn last_line(reader: impl BufRead) -> io::Result<Option<String>> {
    todo!()
}

// 5. Read records that end with ';' (the last one may not). Leave out the
// ';' and any spaces around each record, and skip empty ones. (Lesson 239)
fn records(reader: impl BufRead) -> io::Result<Vec<String>> {
    todo!()
}

// 6. Copy at most `limit` bytes from the reader to the writer, and answer
// how many were copied. (Lesson 240)
fn copy_start(reader: impl Read, limit: u64, mut out: impl Write) -> io::Result<u64> {
    todo!()
}

// 7. A writer that passes everything on, and counts the lines: the number of
// newlines written through it. (Lesson 241)
struct LineCounter<W: Write> {
    inner: W,
    lines: usize,
}

impl<W: Write> Write for LineCounter<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        todo!()
    }

    fn flush(&mut self) -> io::Result<()> {
        todo!()
    }
}

// 8. A reader that never ends: "abcdefghijklmnopqrstuvwxyz" over and over.
// (Lesson 241)
struct Alphabet {
    position: usize, // how many letters were read so far
}

impl Read for Alphabet {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

// A reader that hands out at most 3 bytes per read, like a slow network.
struct Trickle<'a>(&'a [u8]);

impl Read for Trickle<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let count = buffer.len().min(3).min(self.0.len());
        buffer[..count].copy_from_slice(&self.0[..count]);
        self.0 = &self.0[count..];
        Ok(count)
    }
}

#[test]
fn c01_count_bytes() {
    assert_eq!(count_bytes(&b"hello"[..]).unwrap(), 5);
    assert_eq!(count_bytes(io::empty()).unwrap(), 0);
    assert_eq!(count_bytes(io::repeat(7).take(1000)).unwrap(), 1000);
    assert_eq!(count_bytes(Trickle(&[1; 100])).unwrap(), 100);
}

#[test]
fn c02_write_table() {
    let mut out = Vec::new();
    write_table(&mut out, &[("apples", 3), ("kiwis", 12), ("melons", 10000)]).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "apples      3\nkiwis      12\nmelons  10000\n");
    let mut out = Vec::new();
    write_table(&mut out, &[]).unwrap();
    assert!(out.is_empty());
}

#[test]
fn c03_patch() {
    assert_eq!(patch(b"hello world".to_vec(), 6, b"there").unwrap(), b"hello there");
    assert_eq!(patch(b"abc".to_vec(), 0, b"X").unwrap(), b"Xbc");
    assert_eq!(patch(b"abc".to_vec(), 2, b"CDE").unwrap(), b"abCDE");
    assert_eq!(patch(Vec::new(), 0, b"new").unwrap(), b"new");
}

#[test]
fn c04_last_line() {
    assert_eq!(last_line(&b"one\ntwo\nthree\n"[..]).unwrap().as_deref(), Some("three"));
    assert_eq!(last_line(&b"one\ntwo"[..]).unwrap().as_deref(), Some("two"));
    assert_eq!(last_line(&b"one\n\n\n"[..]).unwrap().as_deref(), Some("one"));
    assert_eq!(last_line(&b""[..]).unwrap(), None);
}

#[test]
fn c05_records() {
    let input = "name=Ada; age=36 ;;city=London";
    assert_eq!(records(input.as_bytes()).unwrap(), ["name=Ada", "age=36", "city=London"]);
    assert!(records(&b" ; ;"[..]).unwrap().is_empty());
}

#[test]
fn c06_copy_start() {
    let mut out = Vec::new();
    assert_eq!(copy_start(&b"hello world"[..], 5, &mut out).unwrap(), 5);
    assert_eq!(out, b"hello");
    let mut out = Vec::new();
    assert_eq!(copy_start(&b"hi"[..], 5, &mut out).unwrap(), 2);
    assert_eq!(out, b"hi");
    assert_eq!(copy_start(io::repeat(1), 1_000_000, io::sink()).unwrap(), 1_000_000);
}

#[test]
fn c07_line_counter() {
    let mut counter = LineCounter { inner: Vec::new(), lines: 0 };
    writeln!(counter, "one").unwrap();
    write!(counter, "two\nthree\nfour").unwrap();
    counter.flush().unwrap();
    assert_eq!(counter.lines, 3);
    assert_eq!(counter.inner, b"one\ntwo\nthree\nfour");
}

#[test]
fn c08_alphabet() {
    let mut text = String::new();
    Alphabet { position: 0 }.take(30).read_to_string(&mut text).unwrap();
    assert_eq!(text, "abcdefghijklmnopqrstuvwxyzabcd");

    let mut alphabet = Alphabet { position: 0 };
    let mut small = [0; 3];
    alphabet.read_exact(&mut small).unwrap();
    alphabet.read_exact(&mut small).unwrap();
    assert_eq!(&small, b"def");
    let mut big = [0; 100];
    alphabet.read_exact(&mut big).unwrap();
    assert_eq!(big[0], b'g');
    assert_eq!(big[99], b'a' + (105 % 26) as u8);
}
