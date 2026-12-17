// 062: Looping over an array
//
// Loop over the elements directly rather than over indexes: it is shorter and
// cannot go out of bounds. `.iter()` yields references, and `.enumerate()`
// adds the position.
//
// Run: ./run 62

fn main() {
    let names = ["Ada", "Alan", "Grace"];

    for name in names {
        println!("{name}");
    }

    for (i, name) in names.iter().enumerate() {
        println!("{i}: {name}");
    }

    let mut scores = [1, 2, 3];
    for score in scores.iter_mut() {
        *score *= 10; // iter_mut yields &mut references
    }
    println!("{scores:?}");
}

// TRY IT: find the largest value of an array with a loop and a mutable
// variable.
