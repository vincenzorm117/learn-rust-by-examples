// 080: Printing your own structs
//
// A new struct cannot be printed until you say how. `#[derive(Debug)]` writes
// the `{:?}` version for you. Put it on almost every type you create.
//
// Run: ./run 80

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

struct Plain;

fn main() {
    let p = Point { x: 1, y: -2 };
    println!("{p:?}");
    println!("{p:#?}");
    println!("{}", p.x + p.y);

    let _plain = Plain;
    // println!("{_plain:?}"); // ERROR E0277: `Plain` doesn't implement `Debug`
}

// TRY IT: make a struct that contains two Points, derive Debug for it too, and
// print it with {:#?}.
