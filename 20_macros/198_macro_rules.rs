// 198: Writing a macro
//
// A macro writes code at compile time. `macro_rules!` lists patterns and the
// code that replaces them. Macros are called with `!` and must be defined
// above the place where they are used. Prefer a function whenever one will do.
//
// Run: ./run 198

macro_rules! say_hello {
    () => {
        println!("Hello from a macro");
    };
}

macro_rules! make_function {
    ($name:ident) => {
        fn $name() -> &'static str {
            stringify!($name) // the name as text
        }
    };
}

make_function!(alpha); // writes an entire function
make_function!(beta);

fn main() {
    say_hello!();
    println!("{} {}", alpha(), beta());
}

// TRY IT: give make_function a second parameter for the returned text. Hint:
// $text:expr.
