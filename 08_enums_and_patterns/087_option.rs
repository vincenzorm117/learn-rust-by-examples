// 087: Option: a value that may be missing
//
// Rust has no null. A value that may be absent has the type `Option<T>`, which
// is an ordinary enum with the variants `Some(value)` and `None`. You cannot
// use the inner value without dealing with `None` first.
//
// Run: ./run 87

fn main() {
    print_age(Some(36));
    print_age(None);

    let maybe: Option<i32> = Some(5);
    println!("{maybe:?}");
    // println!("{}", maybe + 1); // ERROR E0369: cannot add `{integer}` to `Option<i32>`
}

fn print_age(age: Option<u32>) {
    match age {
        Some(years) => println!("{years} years old"),
        None => println!("age unknown"),
    }
}

// TRY IT: write a function that returns the first even number in a slice, or
// None.
