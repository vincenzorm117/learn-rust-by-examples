// 003: Placeholders in println!
//
// `{}` in the text is replaced by the next argument. The compiler checks that
// the number of placeholders matches the number of arguments, so a mismatch is
// a compile error, not a runtime surprise.
//
// Run: ./run 3

fn main() {
    println!("{} plus {} is {}", 2, 3, 2 + 3);

    // Numbers pick an argument by position, so you can reuse one.
    println!("{0}, {0}, {1}!", "hip", "hooray");

    // Double the braces to print a literal brace.
    println!("{{}} is a placeholder");
}

// TRY IT: remove one of the arguments from the first println! and read the
// compiler's message.
