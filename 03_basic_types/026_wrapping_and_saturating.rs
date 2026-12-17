// 026: Choosing what overflow does
//
// When you want a specific behaviour, ask for it by name. `wrapping_` goes
// round to the other end, `saturating_` stops at the limit, and `overflowing_`
// gives the wrapped value plus a flag. They behave the same in every build.
//
// Run: ./run 26

fn main() {
    let level: u8 = 250;

    println!("{}", level.wrapping_add(10));
    println!("{}", level.saturating_add(10));
    println!("{:?}", level.overflowing_add(10));

    println!("{}", 5_u8.saturating_sub(9)); // handy: never below zero
}

// TRY IT: which of these would you use for a volume control? For a clock? Try
// each.
