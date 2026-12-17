// 051: Borrowing with &
//
// Moving values in and out is clumsy. `&value` makes a reference: it lets a
// function use the value without owning it. This is called borrowing, and the
// owner keeps the value afterwards.
//
// Run: ./run 51

fn main() {
    let name = String::from("Ada");

    let length = measure(&name); // lend it
    println!("{name} has {length} letters"); // still ours
}

fn measure(text: &String) -> usize {
    text.len()
} // only the reference goes away here

// TRY IT: write a function that takes two &String parameters and returns their
// combined length.
