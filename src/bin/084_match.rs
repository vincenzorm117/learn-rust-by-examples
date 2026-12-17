// 084: match
//
// `match` compares a value with patterns, top to bottom, and runs the first
// that fits. Patterns can pull data out of a variant. There is no fall-
// through, and `match` is an expression with a value.
//
// Run: ./run 84

enum Shape {
    Circle(f64),
    Rectangle { width: f64, height: f64 },
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
        Shape::Rectangle { width, height } => width * height,
    }
}

fn main() {
    println!("{:.2}", area(&Shape::Circle(1.0)));
    println!("{:.2}", area(&Shape::Rectangle { width: 2.0, height: 3.5 }));
}

// TRY IT: add a Square variant and follow the compiler's error to the place
// that needs updating.
