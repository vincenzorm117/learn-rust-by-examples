// 110: unwrap and expect
//
// Both return the value inside `Ok` or `Some`, and panic otherwise. Use them
// in experiments, or when failure would be a bug. `expect` is better, because
// its message records why you were sure.
//
// This program exits with code 101 on purpose.
//
// Run: ./run 110

fn main() {
    let n: i32 = "42".parse().unwrap();
    println!("{n}");

    let first = [7, 8].first().copied().expect("the array is not empty");
    println!("{first}");

    let bad: i32 = "forty-two".parse().expect("config must hold a number");
    println!("{bad}"); // never reached
}

// TRY IT: compare the panic message of expect with that of unwrap.
