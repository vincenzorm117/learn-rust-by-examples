// 024: Integer overflow panics
//
// In a normal (debug) build, arithmetic that does not fit its type stops the
// program with a panic. In a release build it wraps around instead. Treat
// overflow as a bug in both cases.
//
// This program exits with code 101 on purpose.
//
// Run: ./run 24

fn main() {
    let mut level: u8 = 250;

    // `loop` repeats forever (lesson 036); the overflow ends this one.
    loop {
        println!("{level}");
        level += 1;
    }
}

// TRY IT: change the type to u16 and the start value to 65530. Where does it
// stop now?
