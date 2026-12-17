// 156: Returning and storing closures
//
// Return a single kind of closure with `impl Fn`. To choose between different
// closures, or to keep several in a list, use `Box<dyn Fn>`, since each
// closure is a different type.
//
// Run: ./run 156

fn multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    move |n| n * factor // move: `factor` must outlive this function
}

fn operation(name: &str) -> Box<dyn Fn(i32, i32) -> i32> {
    match name {
        "add" => Box::new(|a, b| a + b),
        "max" => Box::new(|a, b| if a > b { a } else { b }),
        _ => Box::new(|_, _| 0),
    }
}

fn main() {
    let triple = multiplier(3);
    println!("{}", triple(5));

    for name in ["add", "max", "?"] {
        println!("{name}: {}", operation(name)(4, 9));
    }
}

// TRY IT: write counter() returning impl FnMut() -> u32 that yields 1, 2, 3,
// and so on.
//
// Next: ./quiz 14 (Closures)
