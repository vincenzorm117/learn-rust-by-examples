// 162: take, skip and endless iterators
//
// Because iterators are lazy, one may be endless, as long as something stops
// it. `take` limits by count and `take_while` by condition.
//
// Run: ./run 162

fn main() {
    for n in (1..).take(3) {
        print!("{n} "); // 1.. has no end
    }
    println!();

    for n in (1..).map(|n| n * n).skip(2).take_while(|&n| n < 60) {
        print!("{n} ");
    }
    println!();

    for c in "ab".chars().cycle().take(5) {
        print!("{c}");
    }
    println!();

    for n in std::iter::successors(Some(1), |n| Some(n * 3)).take(5) {
        print!("{n} ");
    }
    println!();
}

// TRY IT: find the first power of 2 above one million, using successors and
// find.
