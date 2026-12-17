// 179: Cow: borrow if possible, copy if needed
//
// `Cow` (clone on write) holds either a borrowed or an owned value. A function
// can return its input untouched in the common case and build a new `String`
// only when something has to change.
//
// Run: ./run 179

use std::borrow::Cow;

fn without_tabs(text: &str) -> Cow<'_, str> {
    if text.contains('\t') {
        Cow::Owned(text.replace('\t', "    "))
    } else {
        Cow::Borrowed(text) // no copying
    }
}

fn main() {
    for text in ["plain", "a\tb"] {
        let clean = without_tabs(text);
        let how = match &clean {
            Cow::Borrowed(_) => "borrowed",
            Cow::Owned(_) => "owned",
        };
        println!("{clean} ({how}, {} bytes)", clean.len()); // usable as &str
    }
}

// TRY IT: call to_mut() on a borrowed Cow, push a character, and check which
// variant it is afterwards.
//
// Next: ./quiz 16 (Smart pointers)
