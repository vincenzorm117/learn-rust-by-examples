// 126: Traits: shared behaviour
//
// A trait lists methods that a type can promise to have, much like an
// interface. The implementation is written separately from the type, so you
// can add your own trait even to types you did not write, such as `i32`.
//
// Run: ./run 126

trait Describe {
    fn describe(&self) -> String;
}

struct Dog {
    name: String,
}

impl Describe for Dog {
    fn describe(&self) -> String {
        format!("a dog called {}", self.name)
    }
}

impl Describe for i32 {
    fn describe(&self) -> String {
        format!("the number {self}")
    }
}

fn main() {
    let dog = Dog { name: String::from("Rex") };
    println!("{}", dog.describe());
    println!("{}", 5.describe());
    // println!("{}", 2.5.describe()); // ERROR E0689: no such method for floats
}

// TRY IT: implement Describe for bool.
