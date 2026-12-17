// 061: Indexing is always checked
//
// Reading past the end of an array stops the program with a panic; it never
// returns whatever is in memory there. An index the compiler can see is wrong
// is rejected even earlier.
//
// This program exits with code 101 on purpose.
//
// Run: ./run 61

fn main() {
    let numbers = [10, 20, 30];
    // println!("{}", numbers[3]); // ERROR: this operation will panic at runtime

    println!("{:?}", numbers.get(1)); // get returns an Option instead
    println!("{:?}", numbers.get(3));

    // An index the compiler cannot predict is checked while running.
    let index = std::env::args().count() + 2;
    println!("{}", numbers[index]);
}

// TRY IT: make the last line print 30 by changing how `index` is computed.
