// 055: Only one &mut at a time
//
// While a mutable reference is in use, no second one may exist. This rules out
// two parts of a program changing the same value behind each other's back.
//
// Run: ./run 55

fn main() {
    let mut n = 1;

    let a = &mut n;
    // let b = &mut n; *b += 1; // ERROR E0499: cannot borrow `n` as mutable more than once
    *a += 1;

    // Once `a` is no longer used, a new one is fine.
    let c = &mut n;
    *c += 10;

    println!("{n}");
}

// TRY IT: uncomment the line and then make it compile by moving it, without
// deleting anything.
