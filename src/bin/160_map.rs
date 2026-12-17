// 160: map
//
// `map` transforms each item with a closure. The result can be of a different
// type.
//
// Run: ./run 160

fn main() {
    let names = ["ada", "alan"];

    for upper in names.iter().map(|name| name.to_uppercase()) {
        println!("{upper}");
    }

    // A function name works in place of a closure.
    for length in names.into_iter().map(str::len) {
        println!("{length}");
    }
}

// TRY IT: print the squares of 1 to 5 using a range and map.
