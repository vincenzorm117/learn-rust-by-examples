// 034: if and else
//
// The condition needs no parentheses, but the braces are required. The
// condition must be a `bool`.
//
// Run: ./run 34

fn main() {
    let n = 7;

    if n < 0 {
        println!("negative");
    } else if n == 0 {
        println!("zero");
    } else {
        println!("positive");
    }

    // if n { println!("truthy"); } // ERROR E0308: expected `bool`, found integer
}

// TRY IT: add a branch that prints "big" for numbers over 100.
