// 134: Implementing Display
//
// `Display` is the trait behind `{}`. It cannot be derived, because only you
// know how the type should look to users. Implementing it also gives you
// `.to_string()`.
//
// Run: ./run 134

use std::fmt;

struct Money {
    cents: u32,
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // write! is like print!, but writes into f
        write!(f, "${}.{:02}", self.cents / 100, self.cents % 100)
    }
}

fn main() {
    let price = Money { cents: 1905 };
    println!("{price}");

    let text: String = price.to_string();
    println!("{}", text.len());
}

// TRY IT: implement Display for an enum with three variants using match.
