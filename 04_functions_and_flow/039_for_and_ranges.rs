// 039: for loops over ranges
//
// `for` goes through anything that yields items in turn. `0..5` is a range
// that stops before 5. There is no three-part C-style `for`.
//
// Run: ./run 39

fn main() {
    for i in 0..5 {
        print!("{i} ");
    }
    println!();

    // If the counter is not needed, name it `_`.
    for _ in 0..3 {
        print!("ha");
    }
    println!();
}

// TRY IT: sum the numbers from 0 up to but not including 100.
