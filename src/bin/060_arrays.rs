// 060: Arrays
//
// An array holds a fixed number of values of one type. The length is part of
// the type: `[i32; 3]` and `[i32; 4]` are different types. For a list that can
// grow, see `Vec` in lesson 097.
//
// Run: ./run 60

fn main() {
    let primes: [i32; 4] = [2, 3, 5, 7];
    println!("{} of {}", primes[0], primes.len());

    let zeros = [0; 6]; // six copies of 0
    println!("{zeros:?}");

    let mut letters = ['a', 'b'];
    letters[1] = 'z';
    println!("{letters:?}");

    // let wrong: [i32; 3] = [1, 2]; // ERROR E0308: expected an array with a size of 3
}

// TRY IT: make a 3 by 3 grid as an array of arrays and print its middle
// element.
