// 037: loop can return a value
//
// `break` can carry a value out of a `loop`, and that becomes the value of the
// whole expression. `while` and `for` cannot do this, because they might end
// without reaching a `break`.
//
// Run: ./run 37

fn main() {
    let mut n = 1;
    let first_over_100 = loop {
        n *= 3;
        if n > 100 {
            break n;
        }
    };
    println!("{first_over_100}");
}

// TRY IT: return a tuple with the number and how many steps it took.
