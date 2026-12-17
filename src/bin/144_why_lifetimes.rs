// 144: Why lifetimes exist
//
// Every reference has a lifetime: the stretch of code in which it is valid.
// The compiler usually works it out. When a function returns a reference that
// could come from several inputs, it cannot tell which one, and asks you.
//
// Run: ./run 144

// fn longest(a: &str, b: &str) -> &str { if a.len() > b.len() { a } else { b } } // ERROR E0106: missing lifetime specifier

// Returning an owned String avoids the question, at the cost of a copy.
fn longest_copy(a: &str, b: &str) -> String {
    if a.len() > b.len() { a.to_string() } else { b.to_string() }
}

fn main() {
    println!("{}", longest_copy("short", "longer"));
}

// TRY IT: uncomment the first function and read the help text. The next lesson
// applies it.
