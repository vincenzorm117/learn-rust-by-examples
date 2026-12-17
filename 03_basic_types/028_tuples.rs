// 028: Tuples
//
// A tuple groups a fixed number of values, possibly of different types. Read
// the parts by position with `.0`, `.1`, or unpack them all at once with
// `let`.
//
// Run: ./run 28

fn main() {
    let person = ("Ada", 36, 1.65);
    println!("{} is {}", person.0, person.1);

    let (name, age, height) = person; // destructuring
    println!("{name} {age} {height}");

    let (_, only_age, _) = person; // ignore what you do not need
    println!("{only_age}");

    println!("{person:?}");

    let (mut a, mut b) = (1, 2);
    (a, b) = (b, a); // swap
    println!("{a} {b}");
}

// TRY IT: print person.3 and read the error.
