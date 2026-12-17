// 209: Reading input
//
// `read_line` adds to a `String` you provide and keeps the line ending, so
// `trim` the result. It returns 0 at the end of the input. `lines()` goes
// through the rest. Type some numbers, then press Ctrl-D; or try: echo "5 6" |
// ./run 209
//
// Run: ./run 209

use std::io::{self, BufRead, Write};

fn main() -> io::Result<()> {
    print!("First line: ");
    io::stdout().flush()?; // print! alone may not appear right away

    let mut line = String::new();
    let bytes = io::stdin().read_line(&mut line)?;
    if bytes == 0 {
        println!("(no input)");
        return Ok(());
    }
    println!("you typed {:?}", line.trim());

    let mut total = 0;
    for line in io::stdin().lock().lines() {
        for word in line?.split_whitespace() {
            match word.parse::<i32>() {
                Ok(n) => total += n,
                Err(_) => eprintln!("ignoring {word:?}"),
            }
        }
    }
    println!("sum of the numbers after that: {total}");
    Ok(())
}

// TRY IT: write a guessing game with a fixed secret number that says "higher"
// or "lower".
