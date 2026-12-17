// 077: Methods
//
// Functions inside an `impl` block belong to the type. A first parameter of
// `&self` makes it a method, called with a dot. Data and behaviour are written
// separately, and there are no classes.
//
// Run: ./run 77

struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height // `self.` is always required
    }

    fn fits_inside(&self, other: &Rectangle) -> bool {
        self.width <= other.width && self.height <= other.height
    }
}

fn main() {
    let small = Rectangle { width: 2, height: 3 };
    let large = Rectangle { width: 5, height: 5 };
    println!("{} {}", small.area(), large.area());
    println!("{}", small.fits_inside(&large));
}

// TRY IT: add an `is_square` method.
