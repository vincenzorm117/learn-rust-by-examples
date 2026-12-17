// 151: How closures capture variables
//
// A closure borrows what it uses, in the mildest way that works: shared if it
// only reads, mutable if it changes something, and by value if it consumes it.
// The usual borrowing rules then apply.
//
// Run: ./run 151

fn main() {
    let name = String::from("Ada");
    let greet = || println!("hi {name}"); // shared borrow
    greet();
    println!("{name}"); // still usable

    let mut count = 0;
    let mut increment = || count += 1; // mutable borrow; needs `mut`
    increment();
    // println!("{count}"); increment(); // ERROR E0502: still mutably borrowed
    increment();
    println!("{count}");

    let consume = || drop(name); // takes ownership, since drop does
    consume();
    // println!("{name}"); // ERROR E0382: borrow of moved value
}

// TRY IT: call consume() twice and read the error.
