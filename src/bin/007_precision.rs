// 007: Precision
//
// `.N` after the colon sets how many digits follow the decimal point. The
// value is rounded for display only; the number itself does not change.
//
// Run: ./run 7

fn main() {
    let pi = 3.14159;
    println!("{pi:.2}");
    println!("{pi:.0}");

    // Width and precision combine: at least 8 wide, 3 decimals.
    println!("[{pi:8.3}]");

    // On text, precision is a maximum length.
    println!("{:.4}", "truncate");

    println!("{pi}"); // unchanged
}

// TRY IT: print pi with two decimals, padded with zeros to a width of 8.
