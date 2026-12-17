// 101: Changing many elements at once
//
// `retain` keeps the elements that pass a test, `dedup` removes repeated
// neighbours, `drain` takes a range out, and `extend` adds many.
//
// Run: ./run 101

fn main() {
    let mut v = vec![1, 1, 2, 3, 3, 3, 4, 1];

    v.dedup(); // only neighbours, so the last 1 stays
    println!("{v:?}");

    v.retain(|n| *n != 3);
    println!("{v:?}");

    v.extend([7, 8, 9]);
    println!("{v:?}");

    let taken: Vec<i32> = v.drain(..2).collect(); // collect: lesson 163
    println!("{taken:?} {v:?}");
}

// TRY IT: remove every duplicate, not just neighbours. Hint: change the order
// first.
