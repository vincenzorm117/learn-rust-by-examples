// 187: Scoped threads can borrow
//
// `thread::scope` guarantees that its threads finish before it returns.
// Because of that, they may borrow local variables, with the ordinary
// borrowing rules.
//
// Run: ./run 187

use std::thread;

fn main() {
    let mut numbers = vec![1, 2, 3, 4, 5, 6];

    // Two readers at once.
    thread::scope(|s| {
        s.spawn(|| println!("sum {}", numbers.iter().sum::<i32>()));
        s.spawn(|| println!("max {:?}", numbers.iter().max()));
    });

    // Two writers, each with its own half.
    let (left, right) = numbers.split_at_mut(3);
    thread::scope(|s| {
        s.spawn(|| left.iter_mut().for_each(|n| *n *= 10));
        s.spawn(|| right.iter_mut().for_each(|n| *n += 1));
    });
    println!("{numbers:?}");
}

// TRY IT: let both threads in the second scope use `left` and read the
// compiler's objection.
