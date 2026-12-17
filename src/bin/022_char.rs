// 022: Characters
//
// A `char` is one Unicode scalar value, written in single quotes, and always
// takes 4 bytes. Double quotes are for text, so 'a' and "a" have different
// types.
//
// Run: ./run 22

fn main() {
    let letter = 'a';
    let emoji = '🦀';
    let escaped = '\u{e9}'; // by code point
    println!("{letter} {emoji} {escaped}");

    println!("{}", letter.is_alphabetic());
    println!("{}", '7'.is_numeric());
    println!("{}", letter.to_ascii_uppercase());
    println!("{}", emoji.len_utf8()); // bytes needed inside a string
}

// TRY IT: check whether 'é' is alphabetic, and whether it is ASCII (is_ascii).
