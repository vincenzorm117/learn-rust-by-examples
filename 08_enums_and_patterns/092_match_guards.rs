// 092: Extra conditions in match
//
// An `if` after a pattern adds a condition. The compiler does not analyse
// guards when checking that all cases are covered, so you usually need a final
// catch-all.
//
// Run: ./run 92

fn main() {
    for pair in [(2, 2), (3, 9), (5, -5), (1, 4)] {
        let note = match pair {
            (a, b) if a == b => "equal",
            (a, b) if a + b == 0 => "opposites",
            (a, b) if b == a * a => "square",
            _ => "unrelated",
        };
        println!("{pair:?} {note}");
    }
}

// TRY IT: add (0, 0) to the list. It satisfies three guards, so which one
// wins?
