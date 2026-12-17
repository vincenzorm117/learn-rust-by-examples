// 036: loop and break
//
// `loop` repeats until something leaves it. Writing it instead of `while true`
// tells the compiler that the body definitely runs.
//
// Run: ./run 36

fn main() {
    let mut n = 1;
    loop {
        println!("{n}");
        n *= 2;
        if n > 20 {
            break;
        }
    }
    println!("stopped at {n}");
}

// TRY IT: count down from 5 and print "liftoff" after the loop.
