// 031: Parameters
//
// Every parameter needs a written type; the compiler never guesses in a
// function's signature. There are no default values, no optional parameters
// and no overloading.
//
// Run: ./run 31

fn main() {
    repeat_sum(3, 4);
    // repeat_sum(3); // ERROR E0061: takes 2 arguments but 1 was supplied
    // repeat_sum(3, 4.0); // ERROR E0308: mismatched types
}

fn repeat_sum(a: i32, b: i32) {
    println!("{a} + {b} = {}", a + b);
}

// TRY IT: add a third parameter of type &str (the type of text literals) and
// print it as a label.
