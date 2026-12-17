// 065: &str and String
//
// `String` owns its text and can grow. `&str` is a borrowed view of text owned
// by something else, just as a slice is a view of an array. Text literals are
// `&str`, pointing into the program file itself.
//
// Run: ./run 65

fn main() {
    let literal: &str = "hello"; // view of text in the program file
    let owned: String = String::from("hello world"); // owns heap text
    let part: &str = &owned[..5]; // view into `owned`

    println!("{literal} / {owned} / {part}");
    println!("{}", literal == part); // compares the text

    // Convert between them.
    let to_owned: String = literal.to_string();
    let to_view: &str = &to_owned;
    println!("{to_view}");

    // let s: String = "hello"; // ERROR E0308: expected `String`, found `&str`
}

// TRY IT: try literal.push('!') and explain why it cannot work.
