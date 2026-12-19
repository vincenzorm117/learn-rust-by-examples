// 241: Your own readers and writers
//
// To be a Read, a type needs one method, read, and to be a Write, two: write
// and flush. Everything else, such as read_to_string, write_all and write!,
// comes for free. Wrappers that hold another reader or writer can change the
// data on its way through, like BufWriter does.
//
// Run: ./run 241

use std::io::{self, Read, Write};

// A writer that hides digits, then passes the text on.
struct HideDigits<W: Write> {
    inner: W,
}

impl<W: Write> Write for HideDigits<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let hidden: Vec<u8> = bytes.iter().map(|&b| if b.is_ascii_digit() { b'#' } else { b }).collect();
        self.inner.write_all(&hidden)?;
        Ok(bytes.len()) // how many of the caller's bytes we took
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

// A reader that makes up its data: the Fibonacci numbers, with a space
// after each.
struct Fibonacci {
    current: u64,
    next: u64,
    pending: Vec<u8>, // text produced but not read yet
}

impl Read for Fibonacci {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.pending.is_empty() {
            self.pending = format!("{} ", self.current).into_bytes();
            (self.current, self.next) = (self.next, self.current + self.next);
        }
        let count = buffer.len().min(self.pending.len());
        buffer[..count].copy_from_slice(&self.pending[..count]);
        self.pending.drain(..count);
        Ok(count)
    }
}

fn main() -> io::Result<()> {
    let mut out = HideDigits { inner: io::stdout() };
    writeln!(out, "card 4111 1111 1111 1234, expires 12/29")?;
    out.flush()?;

    // It never ends, so take a part of it.
    let numbers = Fibonacci { current: 0, next: 1, pending: Vec::new() };
    let mut text = String::new();
    numbers.take(40).read_to_string(&mut text)?;
    println!("{text}");

    // Readers and writers combine: Fibonacci into HideDigits into stdout.
    let numbers = Fibonacci { current: 0, next: 1, pending: Vec::new() };
    io::copy(&mut numbers.take(20), &mut out)?;
    println!();
    Ok(())
}

// TRY IT: write a reader `Upper<R: Read>` that wraps another reader and
// turns ASCII letters into capitals.
