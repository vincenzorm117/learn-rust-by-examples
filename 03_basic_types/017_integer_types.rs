// 017: Integer types
//
// The type name gives the size in bits. `i` types are signed, `u` types cannot
// be negative. `usize` matches the machine's address size and is used for
// lengths and indexes. When in doubt, use `i32`.
//
// Run: ./run 17

fn main() {
    println!("i8    {} to {}", i8::MIN, i8::MAX);
    println!("u8    {} to {}", u8::MIN, u8::MAX);
    println!("i32   {} to {}", i32::MIN, i32::MAX);
    println!("u64   {} to {}", u64::MIN, u64::MAX);
    println!("i128  {} to {}", i128::MIN, i128::MAX);
    println!("usize is {} bits here", usize::BITS);

    // let negative: u8 = -1; // ERROR E0600: cannot negate an unsigned number

    // Different integer types never mix silently.
    let small: i32 = 1;
    let big: i64 = 2;
    // println!("{}", small + big); // ERROR E0308: mismatched types
    println!("{small} {big}");
}

// TRY IT: print the range of i16 and u16.
