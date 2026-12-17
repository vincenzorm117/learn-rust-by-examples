// 097: Vec: a growable list
//
// `Vec<T>` holds any number of values of one type and lives on the heap.
// `vec![]` creates one with contents. It is the collection you will use most.
//
// Run: ./run 97

fn main() {
    let mut numbers: Vec<i32> = Vec::new();
    numbers.push(10);
    numbers.push(20);
    println!("{numbers:?} has {}", numbers.len());

    let mut names = vec!["Ada", "Alan"];
    names.push("Grace");
    println!("{names:?}");

    println!("{:?}", names.pop()); // the last one, as an Option
    println!("{names:?}");

    // names.push(5); // ERROR E0308: mismatched types
}

// TRY IT: create a vector of the squares of 1 to 10 with a for loop.
