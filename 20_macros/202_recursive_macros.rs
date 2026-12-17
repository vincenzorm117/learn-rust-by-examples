// 202: Recursive macros
//
// A macro can call itself with fewer arguments, until a simple pattern ends
// the recursion. All of it happens at compile time.
//
// Run: ./run 202

macro_rules! largest {
    ($only:expr) => {
        $only
    };
    ($first:expr, $( $rest:expr ),+) => {{
        let a = $first;
        let b = largest!( $( $rest ),+ );
        if a > b { a } else { b }
    }};
}

macro_rules! count {
    () => { 0 };
    ($first:tt $( $rest:tt )*) => { 1 + count!( $( $rest )* ) };
}

fn main() {
    println!("{}", largest!(3, 9, 4));

    // Names made inside a macro do not clash with yours.
    let a = 100;
    println!("{}", largest!(1, a));

    const WORDS: usize = count!(one two three four);
    println!("{WORDS}");
}

// TRY IT: write an `all!` macro that joins any number of conditions with &&.
//
// Next: ./quiz 20 (Macros)
