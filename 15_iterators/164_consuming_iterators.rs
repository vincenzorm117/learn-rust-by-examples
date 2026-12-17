// 164: Reducing to one value
//
// These methods run the iterator to its end, or until the answer is known, and
// return a single result. `max` and `min` return an `Option`, because the
// iterator might be empty.
//
// Run: ./run 164

fn main() {
    let v = [4, 8, 15, 16, 23];

    println!("{}", v.iter().sum::<i32>());
    println!("{}", v.iter().product::<i32>());
    println!("{}", v.iter().count());
    println!("{:?} {:?}", v.iter().min(), v.iter().max());

    println!("{}", v.iter().any(|&n| n > 20)); // stops at the first match
    println!("{}", v.iter().all(|&n| n % 2 == 0));

    println!("{:?}", v.iter().find(|&&n| n > 10));
    println!("{:?}", v.iter().position(|&n| n == 15));

    println!("{:?}", ["kiwi", "fig"].iter().max_by_key(|w| w.len()));
}

// TRY IT: compute the average of the numbers as an f64.
