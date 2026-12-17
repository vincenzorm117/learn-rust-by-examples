// 071: Turning text into values
//
// `.parse()` converts text to another type, which you must name. It can fail,
// so it returns a `Result`: either `Ok(value)` or `Err(problem)`. Lesson 109
// explains how to handle that properly.
//
// Run: ./run 71

fn main() {
    let good: Result<i32, _> = "42".parse(); // `_`: let the compiler fill it in
    println!("{good:?}");

    // `::<f64>` names the type at the call instead.
    println!("{:?}", "2.5".parse::<f64>());
    println!("{:?}", "true".parse::<bool>());

    println!("{:?}", "4x".parse::<i32>());
    println!("{:?}", " 4".parse::<i32>()); // spaces are not ignored
    println!("{:?}", "".parse::<i32>());
}

// TRY IT: find out what error parsing "300" as a u8 gives.
