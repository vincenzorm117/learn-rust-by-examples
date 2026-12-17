// 041: Counting down and in steps
//
// Ranges only go upward: `5..0` is simply empty. Use `.rev()` to go backwards
// and `.step_by(n)` to skip.
//
// Run: ./run 41

fn main() {
    for i in (1..=5).rev() {
        print!("{i} ");
    }
    println!();

    for i in (0..20).step_by(5) {
        print!("{i} ");
    }
    println!();

    let mut passes = 0;
    for _ in (5..0).into_iter() {
        passes += 1;
    }
    println!("5..0 made {passes} passes");
}

// TRY IT: print 100, 90, 80 ... 0. Hint: both methods can be chained; think
// about the order.
