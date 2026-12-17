// 152: move closures
//
// `move` makes the closure take ownership of everything it uses. You need it
// when the closure will outlive the current function, for instance when it is
// returned or sent to a thread. `Copy` values are copied in.
//
// Run: ./run 152

fn main() {
    let names = vec![String::from("Ada"), String::from("Alan")];
    let count = move || names.len(); // names now lives in the closure
    println!("{}", count());
    println!("{}", count());
    // println!("{names:?}"); // ERROR E0382: borrow of moved value

    let mut n = 1;
    let mut bump = move || {
        n += 1; // changes the closure's own copy
        n
    };
    println!("{} {}", bump(), bump());
    n += 100;
    println!("{n}");
}

// TRY IT: remove `move` from the second closure and fix what breaks.
