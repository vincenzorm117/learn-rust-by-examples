// 004: Names inside placeholders
//
// A variable's name can go directly inside the braces. Only plain names work
// there, not expressions such as `{a + b}`.
//
// Run: ./run 4

fn main() {
    let city = "Oslo"; // `let` creates a variable (lesson 009)
    let degrees = 4;

    println!("It is {degrees} degrees in {city}.");

    // Expressions need a placeholder and an argument.
    println!("Tomorrow: {}", degrees + 1);

    // Or give the expression a name.
    println!("Next week: {later}", later = degrees + 10);
}

// TRY IT: add a variable called `country` and print it after the city.
