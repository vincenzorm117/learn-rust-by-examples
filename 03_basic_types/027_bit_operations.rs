// 027: Bit operations
//
// The operators are the same as in C, with one exception: bitwise NOT is `!`,
// not `~`. Integers also have methods for common bit tasks.
//
// Run: ./run 27

fn main() {
    let a = 0b1100_u8;
    let b = 0b1010_u8;

    println!("and {:04b}", a & b);
    println!("or  {:04b}", a | b);
    println!("xor {:04b}", a ^ b);
    println!("not {:08b}", !a);
    println!("shl {:08b}", a << 2);
    println!("shr {:08b}", a >> 2);

    println!("ones: {}", a.count_ones());
    println!("trailing zeros: {}", a.trailing_zeros());
}

// TRY IT: test whether the third bit from the right is set in `a`, using & and
// !=.
