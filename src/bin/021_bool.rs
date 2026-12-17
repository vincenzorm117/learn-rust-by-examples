// 021: Booleans
//
// `bool` has two values, `true` and `false`. Conditions must be real booleans:
// there are no "truthy" numbers or strings. `&&` and `||` skip the right side
// when the left side decides the result.
//
// Run: ./run 21

fn main() {
    let sunny = true;
    let warm = 12 > 20;
    println!("{sunny} {warm}");

    println!("{}", sunny && warm);
    println!("{}", sunny || warm);
    println!("{}", !warm);

    // println!("{}", 1 && sunny); // ERROR E0308: expected `bool`, found integer
}

// TRY IT: write an expression that is true when exactly one of the two is
// true. Hint: != works on booleans.
