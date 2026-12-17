// 201: Macros with several patterns
//
// Like `match`, a macro tries its patterns from top to bottom. Patterns may
// contain fixed words, which lets you design a small syntax of your own.
//
// Run: ./run 201

macro_rules! area {
    (square $side:expr) => {
        $side * $side
    };
    (rectangle $w:expr, $h:expr) => {
        $w * $h
    };
    (circle $r:expr) => {
        std::f64::consts::PI * $r * $r
    };
}

fn main() {
    println!("{}", area!(square 3));
    println!("{}", area!(rectangle 3, 4));
    println!("{:.2}", area!(circle 1.0));

    // area!(triangle 1, 2); // ERROR: no rules expected `triangle`
}

// TRY IT: add the triangle pattern.
