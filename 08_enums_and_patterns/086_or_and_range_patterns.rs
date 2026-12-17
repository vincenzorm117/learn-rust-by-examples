// 086: Several values in one pattern
//
// `|` means "or", and `a..=b` matches a range. Both work for numbers and
// characters.
//
// Run: ./run 86

fn main() {
    for n in [1, 4, 12, 70] {
        let size = match n {
            1 | 2 | 3 => "few",
            4..=9 => "some",
            10..50 => "many", // the end is excluded, as in loops
            _ => "lots",
        };
        println!("{n}: {size}");
    }

    let c = 'K';
    let kind = match c {
        'a'..='z' | 'A'..='Z' => "letter",
        '0'..='9' => "digit",
        _ => "other",
    };
    println!("{c}: {kind}");
}

// TRY IT: write a function that turns a score from 0 to 100 into a letter
// grade.
