// 068: Strings are UTF-8, so there is no s[0]
//
// Text is stored as UTF-8, where one character takes 1 to 4 bytes. `len()`
// counts bytes. Indexing by a single number is not allowed, because it would
// be unclear whether you meant a byte or a character.
//
// Run: ./run 68

fn main() {
    let s = "né🦀";
    println!("{} bytes", s.len());
    println!("{} chars", s.chars().count());

    // let c = s[0]; // ERROR E0277: the type `str` cannot be indexed by `{integer}`

    // Ranges count bytes and must fall between characters, or they panic.
    println!("{}", &s[0..1]);
    println!("{}", &s[1..3]); // é takes two bytes
    println!("{:?}", s.get(1..2)); // get returns None instead of panicking
}

// TRY IT: change the second range to 1..2 and read the panic message.
