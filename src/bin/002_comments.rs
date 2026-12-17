// 002: Comments
//
// Rust has line comments, block comments, and doc comments. Doc comments use
// three slashes and describe the item below them; `cargo doc` turns them into
// web pages.
//
// Run: ./run 2

/// A doc comment: it documents `main`.
fn main() {
    // A line comment runs to the end of the line.
    println!("one"); // It can follow code.

    /* A block comment can span lines,
       /* and unlike in C, block comments can nest. */
       so this is still a comment. */
    println!("two");
}

// TRY IT: comment out the line that prints "one" and run the program again.
