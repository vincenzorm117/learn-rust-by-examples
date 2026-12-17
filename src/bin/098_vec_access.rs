// 098: Reading, inserting and removing
//
// Indexing panics when out of range, while `get` returns an `Option`.
// Inserting or removing in the middle shifts everything after it;
// `swap_remove` avoids that by moving the last element into the gap.
//
// Run: ./run 98

fn main() {
    let mut v = vec!['a', 'b', 'c', 'd', 'e'];

    println!("{} {:?} {:?}", v[0], v.get(1), v.get(99));
    println!("{:?} {:?}", v.first(), v.last());

    v.insert(1, 'X');
    println!("{v:?}");

    let removed = v.remove(1);
    println!("{removed} {v:?}");

    v.swap_remove(0);
    println!("{v:?}");

    v.truncate(2);
    println!("{v:?}");
}

// TRY IT: use contains and is_empty on the vector.
