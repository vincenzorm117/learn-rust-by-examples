// 048: clone makes a real copy
//
// When you do want two independent values, ask for them with `.clone()`. It
// copies the heap data too, so it has a cost, and that cost is visible in the
// code.
//
// Run: ./run 48

fn main() {
    let a = String::from("hi");
    let mut b = a.clone();

    b.push('!');
    println!("{a} {b}"); // both usable, and independent
}

// TRY IT: clone `b` into `c`, change `c`, and confirm that `b` is unaffected.
