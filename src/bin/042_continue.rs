// 042: continue
//
// `continue` skips the rest of the current pass and moves to the next one.
//
// Run: ./run 42

fn main() {
    for i in 1..=10 {
        if i % 3 == 0 {
            continue;
        }
        print!("{i} ");
    }
    println!();
}

// TRY IT: write FizzBuzz for 1 to 20.
