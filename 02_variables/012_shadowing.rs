// 012: Reusing a name: shadowing
//
// A second `let` with the same name creates a new variable that hides the old
// one. Because it is a new variable, it may have a different type. This is
// common when converting a value step by step.
//
// Run: ./run 12

fn main() {
    let input = "   42 ";
    let input = input.trim(); // a new variable, without the spaces
    let input = input.len(); // another one, now a number
    println!("{input}");

    let x = 1;
    {
        let x = 2; // hides the outer x only inside these braces
        println!("inner {x}");
    }
    println!("outer {x}");
}

// TRY IT: in the inner block, change `let x = 2` to `let x = x + 10` and
// predict both outputs.
