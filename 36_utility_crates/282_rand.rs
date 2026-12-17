// 282: rand: random numbers
//
// The standard library has no random numbers; the `rand` crate is the usual
// choice. rand::rng() gives a fast generator, seeded from the operating
// system (lesson 266), that is fine for games, sampling and tests. The
// methods come from traits in rand::prelude: random_range picks from a
// range, and slices gain shuffle and choose.
//
// For results you can repeat, such as tests and simulations, seed a
// generator yourself: the same seed always gives the same numbers.
//
// Run: ./run 282

use rand::prelude::*;
use rand::rngs::StdRng;

fn main() {
    let mut rng = rand::rng();

    let die: u8 = rng.random_range(1..=6);
    let chance: f64 = rng.random(); // between 0 and 1
    let coin = rng.random_bool(0.5);
    println!("die {die}, chance {chance:.3}, heads {coin}");

    let mut cards: Vec<u32> = (1..=10).collect();
    cards.shuffle(&mut rng);
    println!("shuffled {cards:?}");
    println!("one of them: {:?}", ["rock", "paper", "scissors"].choose(&mut rng));
    println!("three of them: {:?}", cards.sample(&mut rng, 3).collect::<Vec<_>>());

    // A fixed seed: these numbers are the same on every run.
    let mut seeded = StdRng::seed_from_u64(42);
    let repeatable: Vec<u32> = (0..5).map(|_| seeded.random_range(0..100)).collect();
    println!("seeded {repeatable:?}");

    // Simulation: estimate pi from random points in a square.
    let inside = (0..1_000_000)
        .filter(|_| {
            let (x, y): (f64, f64) = (rng.random(), rng.random());
            x * x + y * y <= 1.0
        })
        .count();
    println!("pi is about {}", 4.0 * inside as f64 / 1_000_000.0);
}

// TRY IT: roll two dice 10,000 times and print how often each total from 2
// to 12 comes up.
