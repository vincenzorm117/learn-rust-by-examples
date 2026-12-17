// 094: Taking structures apart
//
// Patterns follow the shape of the data and can be nested. `..` ignores the
// remaining parts. They work in `let`, `match`, `for` and function parameters.
//
// Run: ./run 94

struct Point {
    x: i32,
    y: i32,
}

struct Line {
    from: Point,
    to: Point,
}

fn main() {
    let line = Line { from: Point { x: 0, y: 1 }, to: Point { x: 8, y: 9 } };

    let Line { from: Point { x, .. }, to } = line;
    println!("starts at x {x}, ends at {} {}", to.x, to.y);

    let Point { x: renamed, y: _ } = to;
    println!("{renamed}");

    match [1, 2, 3, 4] {
        [first, .., last] => println!("{first} to {last}"),
    }

    println!("{}", add((3, 4)));
}

fn add((a, b): (i32, i32)) -> i32 {
    a + b
}

// TRY IT: match a slice (&[i32]) with the patterns [], [one] and [first, rest
// @ ..].
