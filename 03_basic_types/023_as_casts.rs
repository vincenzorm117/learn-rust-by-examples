// 023: Converting numbers with as
//
// Rust never converts between number types on its own. `as` does it on
// request, and it never fails: if the value does not fit, you silently get a
// different number. Lesson 136 shows conversions that report failure.
//
// Run: ./run 23

fn main() {
    let count: i32 = 7;
    println!("{}", count as f64 / 2.0);

    println!("{}", 3.99_f64 as i32); // the fraction is dropped

    let big: i32 = 300;
    println!("{}", big as u8); // keeps only the low 8 bits: 300 - 256
    println!("{}", -1_i32 as u8);
    println!("{}", 1e10 as i32); // floats stop at the limit instead

    println!("{}", 'a' as u32);
    println!("{}", 98_u8 as char);
    println!("{}", true as i32);
}

// TRY IT: convert 1000 to an i8 and work out why you get that result.
