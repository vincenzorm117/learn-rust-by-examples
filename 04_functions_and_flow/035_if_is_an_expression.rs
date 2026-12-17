// 035: if produces a value
//
// Because `if` is an expression, you can assign its result. This replaces the
// `? :` operator of other languages. Both branches must have the same type.
//
// Run: ./run 35

fn main() {
    let n = 7;
    let kind = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {kind}");

    println!("{}", absolute(-3));

    // let bad = if n > 0 { 1 } else { "one" }; // ERROR E0308: branches have different types
}

fn absolute(n: i32) -> i32 {
    if n < 0 { -n } else { n }
}

// TRY IT: write a function `sign` that returns -1, 0 or 1.
