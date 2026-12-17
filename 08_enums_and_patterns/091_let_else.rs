// 091: let else
//
// `let ... else` unpacks a value or leaves the function. The `else` block must
// not continue past itself, so it has to return, break or panic. The main path
// stays free of nesting.
//
// Run: ./run 91

fn main() {
    describe("width=30");
    describe("nonsense");
}

fn describe(line: &str) {
    let Some((key, value)) = line.split_once('=') else {
        println!("no = in {line:?}");
        return;
    };

    // key and value are available from here on
    println!("{key} is set to {value}");
}

// TRY IT: add a second let else that parses `value` as a number. Hint: the
// pattern is Ok(number).
