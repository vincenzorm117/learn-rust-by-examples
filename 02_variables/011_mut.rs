// 011: Opting in to change with mut
//
// `let mut` makes a variable that can be changed. The keyword tells every
// reader to expect the value to change. The type still cannot change.
//
// Run: ./run 11

fn main() {
    let mut score = 10;
    println!("{score}");

    score = 11;
    println!("{score}");

    score += 5; // there is no ++ or -- in Rust
    println!("{score}");

    // score = "lots"; // ERROR E0308: mismatched types
}

// TRY IT: remove `mut` and see which lines the compiler complains about.
