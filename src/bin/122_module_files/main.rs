// 122: A module in its own file
//
// This lesson is a folder. `mod greetings;` with a semicolon tells the
// compiler to load the module from `greetings.rs` next to this file. The
// contents are the same as they would be inside braces.
//
// Run: ./run 122

mod greetings; // loads greetings.rs

fn main() {
    println!("{}", greetings::hello("Ada"));
    println!("{}", greetings::goodbye("Ada"));
}

// TRY IT: add a third file with a module of your own. Note that a file is
// ignored until some `mod` line names it.
