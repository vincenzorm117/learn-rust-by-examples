// 033: Blocks have values
//
// A block in braces is an expression: its value is that of its last line, if
// that line has no semicolon. This keeps helper variables out of the
// surrounding code.
//
// Run: ./run 33

fn main() {
    let area = {
        let width = 4;
        let height = 5;
        width * height
    };
    println!("{area}");

    // println!("{width}"); // ERROR E0425: not found in this scope

    // With a semicolon at the end, the block's value is ().
    let unit = {
        let _x = 1;
    };
    println!("{unit:?}");
}

// TRY IT: use a block to compute the average of three numbers stored inside
// it.
