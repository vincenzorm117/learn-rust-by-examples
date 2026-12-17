// 090: while let
//
// The loop continues as long as the pattern matches. It is a natural fit for
// taking items until none are left.
//
// Run: ./run 90

fn main() {
    let mut letters = String::from("abc");

    // pop removes the last character, or returns None when empty.
    while let Some(letter) = letters.pop() {
        println!("{letter}, {} left", letters.len());
    }
}

// TRY IT: stop early when the letter 'b' comes out.
