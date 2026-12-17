// 047: Assigning a String moves it
//
// In most languages `b = a` gives you two names for one object. In Rust,
// ownership moves to `b` and `a` can no longer be used. With only one owner,
// the text is freed exactly once. At run time a move copies only the pointer,
// length and capacity, so it is cheap.
//
// Run: ./run 47

fn main() {
    let a = String::from("hi");
    let b = a; // ownership moves from a to b
    println!("{b}");

    // println!("{a}"); // ERROR E0382: borrow of moved value
}

// TRY IT: after the move, declare a new `a` with another `let` and print both.
