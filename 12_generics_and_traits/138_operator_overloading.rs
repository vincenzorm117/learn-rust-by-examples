// 138: Operators are traits
//
// `a + b` calls the `add` method of the `Add` trait, so implementing it makes
// `+` work for your type. The other operators have traits too, all in
// `std::ops`.
//
// Run: ./run 138

use std::ops::{Add, Mul, Neg};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Vec2 {
    x: f64,
    y: f64,
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, other: Vec2) -> Vec2 {
        Vec2 { x: self.x + other.x, y: self.y + other.y }
    }
}

// The right side may be a different type.
impl Mul<f64> for Vec2 {
    type Output = Vec2;
    fn mul(self, factor: f64) -> Vec2 {
        Vec2 { x: self.x * factor, y: self.y * factor }
    }
}

impl Neg for Vec2 {
    type Output = Vec2;
    fn neg(self) -> Vec2 {
        self * -1.0
    }
}

fn main() {
    let a = Vec2 { x: 1.0, y: 2.0 };
    let b = Vec2 { x: 0.5, y: 0.5 };
    println!("{:?}", a + b * 2.0);
    println!("{:?}", -a);
    // println!("{:?}", a - b); // ERROR E0369: cannot subtract `Vec2` from `Vec2`
}

// TRY IT: implement Sub, and Index so that v[0] gives x and v[1] gives y.
