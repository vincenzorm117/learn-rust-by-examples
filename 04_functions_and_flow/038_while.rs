// 038: while
//
// `while` checks its condition before every pass. It suits loops whose end is
// not a simple count.
//
// Run: ./run 38

fn main() {
    // The Collatz sequence: halve if even, otherwise 3n + 1.
    let mut n = 6;
    let mut steps = 0;

    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    println!("{steps} steps");
}

// TRY IT: print each value along the way, then start from 27 instead of 6.
