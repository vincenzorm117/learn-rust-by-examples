// 063: Slices: a view of part of an array
//
// `&a[1..3]` borrows elements 1 and 2 without copying them. The type `&[i32]`
// does not mention a length, so a function taking a slice accepts arrays of
// any size.
//
// Run: ./run 63

fn main() {
    let numbers = [1, 2, 3, 4, 5];

    let middle = &numbers[1..4];
    println!("{middle:?} has {} elements", middle.len());

    println!("{:?} {:?}", &numbers[..2], &numbers[3..]);

    println!("{}", sum(&numbers));
    println!("{}", sum(middle));
}

fn sum(values: &[i32]) -> i32 {
    let mut total = 0;
    for value in values {
        total += value;
    }
    total
}

// TRY IT: call sum with an empty slice: &numbers[2..2].
