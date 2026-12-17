// 066: Prefer &str for parameters
//
// A function that only reads text should take `&str`. A `&String` converts to
// `&str` automatically, so callers can pass either kind. A `&String` parameter
// would refuse literals.
//
// Run: ./run 66

fn main() {
    let owned = String::from("owned");

    println!("{}", first_half(&owned));
    println!("{}", first_half("literal!"));
    println!("{}", first_half(&owned[1..]));
}

fn first_half(text: &str) -> &str {
    &text[..text.len() / 2]
}

// TRY IT: change the parameter type to &String and see which calls stop
// compiling.
