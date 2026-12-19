// 285: rayon: iterators on every core
//
// rayon turns ordinary iterator code (section 15) into parallel code: change
// iter() to par_iter(), and the work is split between threads, one per
// processor, with no threads, channels or locks in sight. It works for any
// work that splits into independent pieces. The closures must be Send and
// Sync (lesson 193), which the compiler checks.
//
// For small amounts of work the splitting costs more than it saves, so
// measure.
//
// Run: ./run 285 (also try it with cargo run --release)

use rayon::prelude::*;
use std::time::Instant;

fn is_prime(n: u64) -> bool {
    n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| !n.is_multiple_of(d))
}

fn main() {
    let numbers: Vec<u64> = (0..3_000_000).collect();

    let start = Instant::now();
    let serial = numbers.iter().filter(|&&n| is_prime(n)).count();
    println!("one thread:   {serial} primes in {:?}", start.elapsed());

    let start = Instant::now();
    let parallel = numbers.par_iter().filter(|&&n| is_prime(n)).count();
    println!("{:>2} threads: {parallel} primes in {:?}", rayon::current_num_threads(), start.elapsed());

    // Most iterator methods are there: map, sum, max, collect, any...
    let sum_of_squares: u64 = (1..=1000_u64).into_par_iter().map(|n| n * n).sum();
    println!("{sum_of_squares}");
    let longest = ["pear", "watermelon", "fig"].par_iter().max_by_key(|word| word.len());
    println!("{longest:?}");

    // collect keeps the original order, even though the work is split.
    let doubled: Vec<u64> = numbers[..5].par_iter().map(|n| n * 2).collect();
    println!("{doubled:?}");

    // Sorting in parallel.
    let mut big: Vec<u64> = (0..2_000_000).map(|n| (n * 7919) % 1_000_003).collect();
    big.par_sort_unstable();
    println!("sorted: {}", big.windows(2).all(|pair| pair[0] <= pair[1]));

    // join runs two closures, possibly at the same time.
    let (evens, odds) = rayon::join(|| numbers.iter().filter(|n| *n % 2 == 0).count(), || numbers.iter().filter(|n| *n % 2 == 1).count());
    println!("{evens} even, {odds} odd");
}

// TRY IT: count the words in all .rs files of this repository with
// par_iter over the paths (lesson 232 lists folders).
