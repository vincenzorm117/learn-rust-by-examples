// 142: Const generics
//
// A generic parameter can be a value instead of a type. This lets one function
// accept arrays of every length while still knowing that length at compile
// time.
//
// Run: ./run 142

fn sum<const N: usize>(values: [i32; N]) -> i32 {
    let mut total = 0;
    for value in values {
        total += value;
    }
    println!("adding {N} values");
    total
}

struct Grid<const WIDTH: usize, const HEIGHT: usize> {
    cells: [[u8; WIDTH]; HEIGHT],
}

impl<const WIDTH: usize, const HEIGHT: usize> Grid<WIDTH, HEIGHT> {
    fn new() -> Self {
        Grid { cells: [[0; WIDTH]; HEIGHT] }
    }
}

fn main() {
    println!("{}", sum([1, 2, 3]));
    println!("{}", sum([10, 20]));

    let grid = Grid::<4, 2>::new();
    println!("{:?}", grid.cells);
}

// TRY IT: write a function that takes two arrays that must have the same
// length.
