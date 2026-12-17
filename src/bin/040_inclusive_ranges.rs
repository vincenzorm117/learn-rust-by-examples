// 040: Inclusive ranges
//
// `1..=5` includes the end. This is also the only way to cover every value of
// a type: for a `u8`, `0..256` does not compile, because 256 is not a `u8`.
//
// Run: ./run 40

fn main() {
    for i in 1..=5 {
        print!("{i} ");
    }
    println!();

    let mut count = 0;
    for _ in 0..=u8::MAX {
        count += 1;
    }
    println!("{count} values");

    for letter in 'a'..='e' {
        print!("{letter}");
    }
    println!();
}

// TRY IT: compute 10 factorial with an inclusive range. Use u64.
