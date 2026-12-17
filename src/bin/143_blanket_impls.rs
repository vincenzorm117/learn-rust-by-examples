// 143: Implementing a trait for every type that fits
//
// `impl<T: Bound> Trait for T` covers all types with that bound at once.
// Together with a trait of your own, it adds new methods to existing types.
// This is how `.to_string()` appears on everything with `Display`.
//
// Run: ./run 143

use std::fmt::Debug;

trait Inspect {
    fn inspect(self, label: &str) -> Self;
}

impl<T: Debug> Inspect for T {
    fn inspect(self, label: &str) -> Self {
        println!("{label} = {self:?}");
        self // hand the value back so calls can be chained
    }
}

fn main() {
    let n = 5.inspect("n") * 2;
    println!("{n}");

    let word = "Hi".to_lowercase().inspect("lower").repeat(2);
    println!("{word}");
}

// TRY IT: write a trait that adds an is_blank method to str (impl Blank for
// str).
//
// Next: ./quiz 12 (Generics and traits)
