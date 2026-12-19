// 226: Duration: a length of time
//
// std::time::Duration is a span of time, stored as whole seconds plus
// nanoseconds, so it is exact and never negative. You make one from a number
// and a unit, and can add, subtract, multiply and compare them. Debug
// printing picks a readable unit.
//
// Run: ./run 226

use std::time::Duration;

fn main() {
    let short = Duration::from_millis(1500);
    let long = Duration::from_secs(90);
    println!("{short:?} and {long:?}");

    println!("{:?}", long + short);
    println!("{:?}", short * 3);
    println!("{:?}", long / 4);
    println!("{}", short < long);

    // Reading it back, in several units.
    println!("{} s, {} ms, {} s as a float", short.as_secs(), short.as_millis(), short.as_secs_f64());
    // as_secs drops the fraction; subsec_millis is the dropped part.
    println!("{} s and {} ms", short.as_secs(), short.subsec_millis());

    // A Duration cannot be negative, so subtracting too much panics, like
    // integer overflow (lesson 024). The checked and saturating versions are
    // safe (lessons 025 and 026).
    println!("{:?}", short.checked_sub(long));
    println!("{:?}", short.saturating_sub(long));
    // println!("{:?}", short - long); // panics: overflow when subtracting durations

    println!("{:?}", Duration::from_secs_f64(0.25));
    println!("{:?}", Duration::ZERO.is_zero());
    println!("{:?}", Duration::from_secs(3600) == Duration::from_mins(60));
}

// TRY IT: print 100_000 seconds as hours, minutes and seconds, using as_secs,
// / and %.
