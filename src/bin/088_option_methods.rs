// 088: Handling Option without match
//
// Methods cover the common cases: a fallback value, a check, or moving on to a
// second option.
//
// Run: ./run 88

fn main() {
    let some = Some(5);
    let none: Option<i32> = None;

    println!("{} {}", some.unwrap_or(0), none.unwrap_or(0));
    println!("{} {}", some.is_some(), none.is_none());
    println!("{:?}", none.or(some));

    // take() removes the value and leaves None behind.
    let mut slot = Some("ticket");
    println!("{:?}", slot.take());
    println!("{slot:?}");

    // map changes the inside, if there is one. |n| n * 2 is a closure,
    // a small unnamed function (lesson 150).
    println!("{:?} {:?}", some.map(|n| n * 2), none.map(|n| n * 2));
}

// TRY IT: use "hello".chars().next().unwrap_or('?') on a full and on an empty
// string.
