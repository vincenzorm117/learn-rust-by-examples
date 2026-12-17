// 029: The unit type ()
//
// `()` is the empty tuple, called unit. It is the value of anything that has
// nothing useful to return, such as `println!` or a function with no return
// type. It plays the role of `void`, but it is a real value.
//
// Run: ./run 29

fn main() {
    let nothing = ();
    println!("{nothing:?}");

    let result = println!("printing...");
    println!("{result:?}");

    // It takes no memory at all.
    println!("{} bytes", size_of::<()>());
}

// TRY IT: print the size of (i32, i32) and of (i32, u8). The second may
// surprise you: alignment adds padding.
//
// Next: ./quiz 3 (Basic types)
