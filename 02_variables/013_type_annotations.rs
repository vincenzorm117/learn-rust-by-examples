// 013: Writing types explicitly
//
// A type goes after the name, following a colon. You need one only when the
// compiler cannot decide on its own, or when you want something other than the
// default.
//
// Run: ./run 13

fn main() {
    let inferred = 7; // whole numbers default to i32
    let explicit: i64 = 7;
    let suffixed = 7i64; // a suffix on the literal also works
    println!("{inferred} {explicit} {suffixed}");

    // Here the text could be parsed as many types, so one is required.
    let parsed: i32 = "123".parse().unwrap(); // unwrap: lesson 110
    println!("{}", parsed + 1);

    // let unclear = "123".parse().unwrap(); // ERROR E0284: type annotations needed
}

// TRY IT: change the type of `parsed` to f64 and fix the line after it. Hint:
// 1 and 1.0 are different types.
