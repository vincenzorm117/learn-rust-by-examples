// 082: Enums
//
// An enum is a type whose value is exactly one of a listed set of variants.
// Variants are written with the enum's name in front.
//
// Run: ./run 82

#[derive(Debug, PartialEq)]
enum Direction {
    North,
    East,
    South,
    West,
}

fn main() {
    let heading = Direction::East;
    println!("{heading:?}");
    println!("{}", heading == Direction::North);

    // Simple variants are numbered from 0 and can be cast.
    println!("{}", Direction::West as i32);

    use Direction::South; // brings one variant into scope
    println!("{:?}", South);
}

// TRY IT: give North the value 10 with `North = 10` and see what West becomes.
