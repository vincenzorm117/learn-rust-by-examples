// 125: Generic structs
//
// Structs and enums can have type parameters as well; `Option<T>` and `Vec<T>`
// are built this way. The `impl<T>` line declares the parameter again. An
// `impl` for one concrete type adds methods only there.
//
// Run: ./run 125

#[derive(Debug)]
struct Pair<T> {
    left: T,
    right: T,
}

impl<T> Pair<T> {
    fn swapped(self) -> Pair<T> {
        Pair { left: self.right, right: self.left }
    }
}

impl Pair<i32> {
    fn sum(&self) -> i32 {
        self.left + self.right
    }
}

fn main() {
    let numbers = Pair { left: 1, right: 2 };
    println!("{}", numbers.sum());
    println!("{:?}", numbers.swapped());

    let words = Pair { left: "a", right: "b" };
    // words.sum(); // ERROR E0599: no method `sum` for `Pair<&str>`
    println!("{:?}", words.swapped());
}

// TRY IT: let the two fields have different types: Pair<A, B>.
