// 167: flatten and flat_map
//
// `flatten` turns an iterator of collections into one flat iterator.
// `flat_map` is `map` followed by `flatten`. An `Option` counts as a
// collection of zero or one items.
//
// Run: ./run 167

fn main() {
    let nested = vec![vec![1, 2], vec![], vec![3]];
    let flat: Vec<i32> = nested.into_iter().flatten().collect();
    println!("{flat:?}");

    let words: Vec<&str> = ["a b", "c"].iter().flat_map(|line| line.split(' ')).collect();
    println!("{words:?}");

    let present: Vec<i32> = [Some(1), None, Some(3)].into_iter().flatten().collect();
    println!("{present:?}");
}

// TRY IT: list every (row, column) pair of a 3 by 2 grid with flat_map.
