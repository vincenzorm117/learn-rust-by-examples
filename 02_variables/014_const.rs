// 014: Constants
//
// A `const` is computed at compile time and must have a written type. Unlike
// `let`, it can live outside any function. The convention is upper case with
// underscores.
//
// Run: ./run 14

const SECONDS_PER_HOUR: u32 = 60 * 60;

fn main() {
    const HOURS: u32 = 3; // also allowed inside a function
    println!("{}", HOURS * SECONDS_PER_HOUR);

    // const TOTAL: u32 = std::process::id(); // ERROR E0015: not known at compile time
}

// TRY IT: add a SECONDS_PER_DAY constant defined in terms of SECONDS_PER_HOUR.
