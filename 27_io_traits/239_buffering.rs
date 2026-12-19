// 239: Buffered reading and writing
//
// Each read or write on a file or socket is a request to the operating
// system, which is slow. BufReader reads big pieces and hands them out in
// small ones; BufWriter collects small writes and passes them on in big
// ones. BufReader also adds line-based reading (lesson 209), through the
// BufRead trait.
//
// A BufWriter writes what is left when it is dropped, but then it cannot
// report errors, so call flush yourself.
//
// Run: ./run 239

use std::io::{self, BufRead, BufReader, BufWriter, Write};

// A Write that only counts how often it is called (lesson 241 explains how).
struct CountingWriter {
    calls: usize,
}

impl Write for CountingWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.calls += 1;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn main() -> io::Result<()> {
    let mut direct = CountingWriter { calls: 0 };
    for i in 0..1000 {
        write!(direct, "{i} ")?;
    }
    println!("unbuffered: {} writes", direct.calls);

    let mut buffered = BufWriter::new(CountingWriter { calls: 0 });
    for i in 0..1000 {
        write!(buffered, "{i} ")?;
    }
    buffered.flush()?;
    println!("buffered: {} writes", buffered.get_ref().calls);

    // Reading lines and pieces from anything that implements Read.
    let input = "first line\nsecond line\n";
    let mut reader = BufReader::new(input.as_bytes());

    let mut line = String::new();
    reader.read_line(&mut line)?; // keeps the newline
    println!("{line:?}");

    let mut lines = reader.lines(); // without the newline
    println!("{:?}", lines.next());
    let mut reader = BufReader::new("key=value;other=thing;last".as_bytes());

    // read_until stops after a chosen byte; split goes through all parts.
    let mut part = Vec::new();
    reader.read_until(b';', &mut part)?;
    println!("{:?}", String::from_utf8_lossy(&part));
    for part in reader.split(b';') {
        println!("{:?}", String::from_utf8(part?).unwrap());
    }

    // stdout is line-buffered already; locking it once makes many small
    // writes faster still.
    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    for i in 1..=3 {
        writeln!(out, "line {i}")?;
    }
    out.flush()?;
    Ok(())
}

// TRY IT: time writing a million short lines to a file with and without a
// BufWriter (lesson 227 shows how to time).
