// 166: zip, chain and enumerate
//
// `zip` walks two iterators side by side and stops at the shorter one. `chain`
// runs one after the other. `enumerate` adds a counter.
//
// Run: ./run 166

fn main() {
    let names = ["Ada", "Alan", "Grace"];
    let ages = [36, 41];

    for (name, age) in names.iter().zip(ages) {
        println!("{name} {age}");
    }

    let all: Vec<i32> = (1..3).chain(8..10).collect();
    println!("{all:?}");

    for (i, name) in names.iter().enumerate().skip(1) {
        println!("{i} {name}");
    }

    // unzip splits pairs into two collections.
    let (small, large): (Vec<i32>, Vec<i32>) = (1..4).map(|n| (n, n * 100)).unzip();
    println!("{small:?} {large:?}");
}

// TRY IT: compute the sum of the products of two lists, pair by pair.
