// 020: Floating-point numbers
//
// `f64` is the default and `f32` is the smaller one. Integers and floats do
// not mix without an explicit conversion. As in other languages, most decimal
// fractions are only approximated.
//
// Run: ./run 20

fn main() {
    let x = 7.0 / 2.0;
    println!("{x}");

    println!("{}", 0.1 + 0.2);
    println!("{}", 2.0_f64.sqrt());
    println!("{} {}", 2.5_f64.round(), 2.5_f64.floor());

    // println!("{}", 2.0 * 3); // ERROR E0277: cannot multiply a float by an integer

    // Dividing by zero is defined for floats.
    println!("{} {}", 1.0 / 0.0, 0.0_f64 / 0.0);
}

// TRY IT: compute the area of a circle with radius 3 using
// std::f64::consts::PI.
