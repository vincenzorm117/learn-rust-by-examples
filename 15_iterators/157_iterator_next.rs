// 157: Iterators and next
//
// An iterator hands out items one at a time: `next` returns `Some(item)` until
// it runs out, then `None`. A `for` loop is just this, written more
// conveniently.
//
// Run: ./run 157

fn main() {
    let numbers = [10, 20];

    let mut it = numbers.iter(); // mut: next changes its position
    println!("{:?}", it.next());
    println!("{:?}", it.next());
    println!("{:?}", it.next());

    // What `for n in &numbers` does behind the scenes:
    let mut it = (&numbers).into_iter();
    while let Some(n) = it.next() {
        println!("{n}");
    }
}

// TRY IT: call next once, then use `for` on the rest of the iterator.
