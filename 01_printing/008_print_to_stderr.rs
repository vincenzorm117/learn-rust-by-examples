// 008: eprintln! and print!
//
// `eprintln!` writes to standard error, which is where messages about problems
// belong. `print!` is `println!` without the line ending.
//
// Run: ./run 8

fn main() {
    print!("same ");
    print!("line");
    println!();

    println!("a result");
    eprintln!("a diagnostic");
}

// TRY IT: run `./run 8 2>/dev/null` and see which line disappears.
//
// Next: ./quiz 1 (Printing)
