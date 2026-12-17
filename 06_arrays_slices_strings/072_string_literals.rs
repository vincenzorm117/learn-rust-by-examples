// 072: Special string literals
//
// Raw strings ignore escapes, which helps with paths and patterns. A backslash
// at the end of a line joins it to the next one. `b"..."` gives bytes instead
// of text.
//
// Run: ./run 72

fn main() {
    println!("tab:\t| quote:\" | backslash:\\");

    println!(r"C:\new\table"); // raw: no escapes
    println!(r#"she said "hi""#); // # lets it contain quotes

    println!(
        "one long \
         line"
    ); // leading spaces on the next line are skipped

    println!("two
lines");

    let bytes = b"abc";
    println!("{bytes:?}");
}

// TRY IT: write a raw string that contains the characters "# inside it. Hint:
// use more # signs.
//
// Next: ./quiz 6 (Arrays, slices and strings)
