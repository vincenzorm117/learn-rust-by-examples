// 120: use: shorter paths
//
// `use` brings a name into scope so you can skip the full path. `as` renames
// it. Imports belong to the module or block they are written in.
//
// Run: ./run 120

mod shapes {
    pub fn square_area(side: f64) -> f64 {
        side * side
    }
    pub fn circle_area(radius: f64) -> f64 {
        std::f64::consts::PI * radius * radius
    }
}

use shapes::{circle_area, square_area as area_of_square};
use std::collections::BTreeSet;

fn main() {
    println!("{:.1}", circle_area(1.0));
    println!("{:.1}", area_of_square(3.0));
    println!("{:?}", BTreeSet::from([3, 1, 2]));

    // Without `use`, the full path always works.
    println!("{}", std::cmp::max(3, 9));
}

// TRY IT: import std::cmp::max and shorten the last line.
