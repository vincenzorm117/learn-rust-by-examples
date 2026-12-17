// 127: Trait bounds
//
// Inside a generic function you may only do what every possible `T` supports.
// A bound such as `T: PartialOrd` narrows the choice of types, and in return
// you can use that trait's abilities.
//
// Run: ./run 127

use std::fmt::Display;

fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut best = items[0];
    for &item in items {
        if item > best {
            best = item;
        }
    }
    best
}

fn announce<T: Display>(item: T) {
    println!("*** {item} ***");
}

// fn compare<T>(a: T, b: T) -> bool { a > b } // ERROR E0369: `>` cannot be applied to type `T`

fn main() {
    announce(largest(&[3, 8, 5]));
    announce(largest(&[1.5, 0.2]));
    announce(largest(&['x', 'b']));

    // announce(vec![1]); // ERROR E0277: `Vec` doesn't implement `Display`
}

// TRY IT: remove `+ Copy` and read the errors. Which lines need it, and why?
