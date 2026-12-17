// 170: Box: a value on the heap
//
// `Box<T>` owns one value stored on the heap and frees it when dropped. You
// mostly use a `Box` like the value itself. It is useful for large values, for
// `dyn Trait`, and for the recursive types in the next lesson.
//
// Run: ./run 170

fn main() {
    let boxed = Box::new(5);
    println!("{}", *boxed + 1); // * gets at the value
    println!("{boxed}");

    let big = Box::new([0_u8; 10_000]);
    println!("the box itself: {} bytes", size_of_val(&big));
    println!("its contents: {} bytes", size_of_val(&*big));

    let moved = big; // moves the pointer, not the 10,000 bytes
    println!("{}", moved.len());

    let text = Box::new(String::from("hi"));
    let unboxed: String = *text; // takes the value out
    println!("{unboxed}");
}

// TRY IT: is a cloned Box a second pointer to the same value or a separate
// copy? Change one and check.
