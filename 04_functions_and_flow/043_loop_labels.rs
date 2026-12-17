// 043: Loop labels
//
// A label, written with a leading apostrophe, names a loop so that `break` or
// `continue` inside a nested loop can target the outer one.
//
// Run: ./run 43

fn main() {
    'rows: for row in 1..=5 {
        for column in 1..=5 {
            if row * column == 12 {
                println!("found {row} x {column}");
                break 'rows; // leaves both loops
            }
        }
        println!("row {row} done");
    }
}

// TRY IT: change `break 'rows` to a plain `break` and explain the different
// output.
