// 019: Integer division and remainder
//
// Dividing two integers gives an integer, dropping the fraction (rounding
// toward zero). `%` is the remainder and takes the sign of the left side.
// `rem_euclid` never returns a negative result.
//
// Run: ./run 19

fn main() {
    println!("{}", 7 / 2);
    println!("{}", -7 / 2); // toward zero, so not -4

    println!("{}", 7 % 3);
    println!("{}", -7 % 3); // negative, unlike in Python
    println!("{}", (-7_i32).rem_euclid(3));

    // println!("{}", 1 / 0); // ERROR: this operation will panic at runtime
}

// TRY IT: given 135 minutes, print the hours and the remaining minutes.
