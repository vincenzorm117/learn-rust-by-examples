// 025: checked_add: detecting overflow
//
// The `checked_` methods return `Some(result)` when it fits and `None` when it
// does not. That type is called `Option` and lesson 087 covers it; printing it
// is enough for now.
//
// Run: ./run 25

fn main() {
    let level: u8 = 250;

    println!("{:?}", level.checked_add(5));
    println!("{:?}", level.checked_add(6));
    println!("{:?}", 10_u8.checked_sub(11));
    println!("{:?}", 10_i32.checked_div(0));
}

// TRY IT: find the largest number you can pass to 100_i8.checked_mul() without
// getting None... and the smallest.
