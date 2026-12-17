// 049: Simple values are copied, not moved
//
// Numbers, `bool`, `char`, and tuples or arrays of them hold everything in the
// variable itself. Such types are marked `Copy`: assignment duplicates them
// and the original stays usable.
//
// Run: ./run 49

fn main() {
    let a = 5;
    let b = a; // copied
    println!("{a} {b}");

    let point = (1, 2.5);
    let same = point;
    println!("{point:?} {same:?}");

    // A tuple containing a String is not Copy.
    let mixed = (1, String::from("one"));
    let taken = mixed;
    println!("{taken:?}");
    // println!("{mixed:?}"); // ERROR E0382: borrow of moved value
}

// TRY IT: is &str Copy? Assign a text literal to a second variable and print
// both to find out.
