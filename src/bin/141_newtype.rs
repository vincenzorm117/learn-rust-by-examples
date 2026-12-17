// 141: The orphan rule and the newtype pattern
//
// You may implement a trait for a type only if you own the trait or the type.
// Otherwise two libraries could clash. To get around it, wrap the foreign type
// in a tuple struct of your own; the wrapper has no run-time cost.
//
// Run: ./run 141

use std::fmt;

// impl fmt::Display for Vec<i32> {} // ERROR E0117: neither the trait nor the type is ours

struct List(Vec<i32>);

impl fmt::Display for List {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[")?;
        for (i, n) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, " | ")?;
            }
            write!(f, "{n}")?;
        }
        write!(f, "]")
    }
}

fn main() {
    println!("{}", List(vec![1, 2, 3]));
    println!("{}", size_of::<List>() == size_of::<Vec<i32>>());
}

// TRY IT: wrap a String in a Password type whose Debug output is always "***".
