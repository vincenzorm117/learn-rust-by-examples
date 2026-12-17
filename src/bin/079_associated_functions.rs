// 079: Functions without self
//
// A function in an `impl` block without `self` is called on the type, with
// `::`. Rust has no constructors; by convention a function named `new` does
// that job. `Self` is short for the type being implemented.
//
// Run: ./run 79

struct Circle {
    radius: f64,
}

impl Circle {
    fn new(radius: f64) -> Self {
        Self { radius }
    }

    fn unit() -> Self {
        Self::new(1.0)
    }

    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

fn main() {
    println!("{:.2}", Circle::new(2.0).area());
    println!("{:.2}", Circle::unit().area());
}

// TRY IT: add Circle::from_diameter.
