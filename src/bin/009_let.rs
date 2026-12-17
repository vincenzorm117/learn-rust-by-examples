// 009: Creating variables with let
//
// `let` creates a variable. You rarely write its type: Rust works it out from
// the value and from how the variable is used later. The type is still fixed
// at compile time.
//
// Run: ./run 9

fn main() {
    let apples = 5;
    let name = "Ada";
    println!("{name} has {apples} apples");

    // A variable can be declared first and given its value later,
    // but the compiler insists it has a value before you read it.
    let total;
    // println!("{total}"); // ERROR E0381: used before it has a value
    total = apples + 1;
    println!("{total}");
}

// TRY IT: create a variable for your age and print it.
