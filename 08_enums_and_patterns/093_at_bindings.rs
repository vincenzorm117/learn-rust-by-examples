// 093: Naming a matched value with @
//
// `name @ pattern` tests the value against the pattern and also keeps it under
// a name.
//
// Run: ./run 93

fn main() {
    for age in [4, 15, 40] {
        match age {
            baby @ 0..=5 => println!("{baby}: small child"),
            teen @ 13..=19 => println!("{teen}: teenager"),
            other => println!("{other}: someone else"),
        }
    }
}

// TRY IT: match an Option<i32> with the pattern Some(n @ 1..=9).
