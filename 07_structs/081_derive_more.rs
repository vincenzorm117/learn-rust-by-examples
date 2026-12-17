// 081: Deriving copying and comparing
//
// Your own types are neither cloneable, copyable nor comparable until you ask.
// `Clone` adds `.clone()`, `Copy` makes assignment copy instead of move, and
// `PartialEq` adds `==`. `Copy` is possible only if every field is `Copy`.
//
// Run: ./run 81

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone, PartialEq)]
struct Named {
    name: String, // String is not Copy, so Named cannot be either
    at: Point,
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a; // copied
    println!("{a:?} {}", a == b);

    let home = Named { name: String::from("home"), at: a };
    let copy = home.clone();
    println!("{}", home == copy);
    println!("{} {} {}", copy.name, copy.at.x, copy.at.y);
}

// #[derive(Clone, Copy)] struct Bad { s: String } // ERROR E0204: `Copy` cannot be implemented

// TRY IT: remove PartialEq from Point only. Why does Named stop compiling as
// well?
//
// Next: ./quiz 7 (Structs)
