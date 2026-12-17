// 006: Width and alignment
//
// After a colon you can give a minimum width. `<`, `^` and `>` align left,
// centre and right. A character before the arrow is used as padding instead of
// spaces.
//
// Run: ./run 6

fn main() {
    println!("[{:<8}]", "left");
    println!("[{:^8}]", "mid");
    println!("[{:>8}]", "right");

    println!("[{:*^9}]", "fill");
    println!("[{:05}]", 42); // a leading 0 pads numbers with zeros

    let width = 12;
    println!("[{:>width$}]", "variable"); // `$` reads the width from a variable
}

// TRY IT: print a three-row table of items and prices with the prices right-
// aligned.
