// 100: Sorting
//
// `sort` orders in place. For other orders, pass a closure (lesson 150) that
// says what to compare. Floats have no total order because of NaN, so they
// need `total_cmp`.
//
// Run: ./run 100

fn main() {
    let mut numbers = vec![3, 1, 2];
    numbers.sort();
    println!("{numbers:?}");
    numbers.reverse();
    println!("{numbers:?}");

    let mut words = vec!["pear", "fig", "banana"];
    words.sort(); // alphabetical
    println!("{words:?}");
    words.sort_by_key(|word| word.len());
    println!("{words:?}");

    let mut floats = vec![2.5_f64, -1.0, 9.75];
    // floats.sort(); // ERROR E0277: the trait `Ord` is not implemented for floats
    floats.sort_by(|a, b| a.total_cmp(b));
    println!("{floats:?}");
}

// TRY IT: sort the numbers from largest to smallest in one call, using sort_by
// and b.cmp(a).
