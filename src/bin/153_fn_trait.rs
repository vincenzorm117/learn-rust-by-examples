// 153: Taking a closure as a parameter: Fn
//
// Each closure has its own unnamed type, so functions accept them through
// traits. `Fn(i32) -> i32` fits anything that can be called any number of
// times without changing its captures. Ordinary functions qualify too.
//
// Run: ./run 153

fn apply_twice(f: impl Fn(i32) -> i32, n: i32) -> i32 {
    f(f(n))
}

fn add_one(n: i32) -> i32 {
    n + 1
}

fn main() {
    let step = 5;
    println!("{}", apply_twice(|n| n + step, 10));
    println!("{}", apply_twice(add_one, 10)); // a plain function

    // `fn(i32) -> i32` in lower case is a function pointer type.
    // It also accepts closures that capture nothing.
    let table: [fn(i32) -> i32; 2] = [add_one, |n| n * n];
    for f in table {
        println!("{}", f(9));
    }
}

// TRY IT: write `compose(f, g, x)` that returns g(f(x)).
