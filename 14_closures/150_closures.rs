// 150: Closures
//
// A closure is a small unnamed function, written `|parameters| body`. Types
// are usually inferred. Unlike an `fn`, it can use variables from the code
// around it.
//
// Run: ./run 150

fn main() {
    let add = |a, b| a + b;
    println!("{}", add(2, 3));

    let describe = |n: i32| -> String {
        let kind = if n % 2 == 0 { "even" } else { "odd" };
        format!("{n} is {kind}")
    };
    println!("{}", describe(4));

    let factor = 10;
    let scale = |n| n * factor; // uses `factor` from outside
    println!("{}", scale(7));

    // fn inner(n: i32) -> i32 { n * factor } // ERROR E0434: an fn can't capture its environment
}

// TRY IT: call `add` with two floats on the line after the first call. Why is
// that rejected?
