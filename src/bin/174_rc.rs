// 174: Rc: several owners
//
// Sometimes a value has no single obvious owner. `Rc<T>` counts its owners:
// `Rc::clone` adds one, dropping one subtracts, and the value is freed at
// zero. The contents are read-only, and it works only within one thread.
//
// Run: ./run 174

use std::rc::Rc;

fn main() {
    let shared = Rc::new(String::from("config"));
    println!("owners: {}", Rc::strong_count(&shared));

    let second = Rc::clone(&shared); // copies the pointer, not the text
    {
        let _third = Rc::clone(&shared);
        println!("owners: {}", Rc::strong_count(&shared));
    }
    println!("owners: {}", Rc::strong_count(&shared));

    println!("{shared} {second} {}", Rc::ptr_eq(&shared, &second));

    drop(shared);
    println!("{second}"); // still alive

    // second.push('!'); // ERROR E0596: cannot borrow data in an `Rc` as mutable
}

// TRY IT: use Rc::try_unwrap to get the String back out of the last owner.
