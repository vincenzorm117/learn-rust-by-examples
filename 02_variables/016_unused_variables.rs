// 016: Unused variables and underscores
//
// The compiler warns about variables you never read, because they are often
// mistakes. A leading underscore says "I know". A bare `_` is not a variable
// at all: it throws the value away.
//
// Run: ./run 16

fn main() {
    let _planned = 10; // no warning, thanks to the underscore

    let _ = 2 + 2; // computed and discarded; nothing is stored

    let used = 5;
    println!("{used}");

    // println!("{}", _); // ERROR: `_` is not a variable and cannot be read
}

// TRY IT: remove the underscore from `_planned` and look at the warning. The
// program still runs.
//
// Next: ./quiz 2 (Variables)
