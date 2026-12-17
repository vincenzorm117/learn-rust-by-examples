// 124: Generic functions
//
// `<T>` declares a type parameter, so one function works for many types. The
// compiler makes a separate, fully specialised copy for each type used, so
// there is no cost at run time.
//
// Run: ./run 124

fn last_or<T>(mut items: Vec<T>, fallback: T) -> T {
    match items.pop() {
        Some(item) => item,
        None => fallback,
    }
}

fn pair<A, B>(a: A, b: B) -> (A, B) {
    (a, b)
}

fn main() {
    println!("{}", last_or(vec![1, 2, 3], 0));
    println!("{}", last_or(Vec::new(), "nothing"));
    println!("{:?}", pair('x', 2.5));

    // last_or(vec![1, 2], "three"); // ERROR E0308: both must be the same T
}

// TRY IT: write a generic function `swap` that turns (A, B) into (B, A).
