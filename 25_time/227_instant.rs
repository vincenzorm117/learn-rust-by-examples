// 227: Instant: measuring how long something takes
//
// Instant::now() reads a clock that only ever moves forward, which is what
// you want for measuring. elapsed() is the time since then, as a Duration.
//
// An Instant is not a date: it means nothing outside the running program, and
// cannot be printed as a time of day. For that, see SystemTime (lesson 228).
//
// Run: ./run 227 (and ./run 227 again with cargo run --release: much faster)

use std::time::{Duration, Instant};

fn count_primes(below: u32) -> usize {
    (2..below).filter(|&n| (2..n).take_while(|d| d * d <= n).all(|d| n % d != 0)).count()
}

// Runs a function and answers with its result and how long it took.
fn timed<T>(f: impl FnOnce() -> T) -> (T, Duration) {
    let start = Instant::now();
    let result = f();
    (result, start.elapsed())
}

fn main() {
    let start = Instant::now();

    let (primes, time) = timed(|| count_primes(200_000));
    println!("{primes} primes in {time:?}");

    let (primes, time) = timed(|| count_primes(400_000));
    println!("{primes} primes in {time:?}");

    // Instants can be compared and subtracted, giving a Duration.
    let now = Instant::now();
    println!("total so far: {:?}", now.duration_since(start));
    println!("{}", now > start);

    // A deadline: an Instant in the future.
    let deadline = Instant::now() + Duration::from_millis(50);
    let mut rounds = 0;
    while Instant::now() < deadline {
        rounds += 1;
    }
    println!("checked the clock {rounds} times in 50ms");
}

// TRY IT: time how long it takes to sort a Vec of a million numbers in
// reverse order, then in random order (use the numbers' squares modulo some
// prime as "random").
