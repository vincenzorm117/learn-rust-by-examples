// 118: Many results at once
//
// Collecting results into a `Result<Vec<_>, _>` gives either all the values or
// the first error. `map` and `collect` belong to iterators, which start at
// lesson 157.
//
// Run: ./run 118

use std::num::ParseIntError;

fn parse_all(text: &str) -> Result<Vec<i32>, ParseIntError> {
    text.split(',').map(|part| part.trim().parse()).collect()
}

fn main() {
    println!("{:?}", parse_all("1, 2, 3"));
    println!("{:?}", parse_all("1, two, 3"));

    // Or keep the good ones and skip the rest.
    let mut good: Vec<i32> = Vec::new();
    for part in "1,two,3".split(',') {
        if let Ok(n) = part.parse() {
            good.push(n);
        }
    }
    println!("{good:?}");
}

// TRY IT: change the loop to also count how many parts were skipped.
//
// Next: ./quiz 10 (Error handling)
