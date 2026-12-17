// 161: filter and filter_map
//
// `filter` keeps items for which the closure returns `true`. It receives a
// reference to each item, so `&n` in the closure unpacks it. `filter_map`
// filters and transforms in one step.
//
// Run: ./run 161

fn main() {
    for n in (1..=10).filter(|&n| n % 3 == 0) {
        print!("{n} ");
    }
    println!();

    // Keep what parses, skip the rest.
    let words = ["5", "x", "7"];
    for n in words.iter().filter_map(|w| w.parse::<i32>().ok()) {
        print!("{n} ");
    }
    println!();
}

// TRY IT: print the squares of the even numbers up to 10, combining filter and
// map.
