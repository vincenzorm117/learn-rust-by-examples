// 169: Writing your own iterator
//
// Implement `Iterator` by giving an `Item` type and a `next` method. All the
// other methods, such as `map` and `sum`, then come for free as default
// methods.
//
// Run: ./run 169

struct Countdown {
    current: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.current == 0 {
            return None;
        }
        let value = self.current;
        self.current -= 1;
        Some(value)
    }
}

fn main() {
    for n in (Countdown { current: 3 }) {
        println!("{n}");
    }

    let odd: Vec<u32> = Countdown { current: 9 }.filter(|n| n % 2 == 1).collect();
    println!("{odd:?}");
    println!("{}", Countdown { current: 100 }.sum::<u32>());
}

// TRY IT: write an iterator that yields the Fibonacci numbers, and print those
// below 100.
//
// Next: ./quiz 15 (Iterators)
