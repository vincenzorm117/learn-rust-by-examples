// 149: Several lifetimes, and lifetimes with generics
//
// Use separate names when references are unrelated, so that callers are not
// restricted for no reason. Lifetimes are listed before type parameters.
//
// Run: ./run 149

use std::fmt::Display;

struct Highlighter<'t, 'w> {
    text: &'t str,
    word: &'w str,
}

impl<'t, 'w> Highlighter<'t, 'w> {
    // Tied only to the text, not to the search word.
    fn find(&self) -> Option<&'t str> {
        let start = self.text.find(self.word)?;
        Some(&self.text[start..])
    }
}

fn pick<'a, T: Display>(items: &'a [T], label: &str) -> Option<&'a T> {
    println!("picking {label}");
    items.last()
}

fn main() {
    let text = String::from("the quick brown fox");
    let found;
    {
        let word = String::from("brown");
        found = Highlighter { text: &text, word: &word }.find();
    } // word is gone, but `found` does not depend on it
    println!("{found:?}");

    println!("{:?}", pick(&[1, 2, 3], "a number"));
}

// TRY IT: use one lifetime for both fields and see what breaks in main.
//
// Next: ./quiz 13 (Lifetimes)
