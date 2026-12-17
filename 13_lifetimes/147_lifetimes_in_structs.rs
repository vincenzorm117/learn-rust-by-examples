// 147: Structs that hold references
//
// A struct with a reference field needs a lifetime parameter. It means a value
// of this struct cannot outlive the data it points to. If that becomes a
// burden, store owned data instead.
//
// Run: ./run 147

#[derive(Debug)]
struct Excerpt<'a> {
    text: &'a str,
}

impl<'a> Excerpt<'a> {
    fn first_sentence(source: &'a str) -> Excerpt<'a> {
        let end = source.find('.').unwrap_or(source.len());
        Excerpt { text: &source[..end] }
    }

    fn length(&self) -> usize {
        self.text.len()
    }
}

fn main() {
    let novel = String::from("Call me Ishmael. Some years ago...");
    let excerpt = Excerpt::first_sentence(&novel);
    println!("{excerpt:?} {}", excerpt.length());

    // drop(novel); println!("{excerpt:?}"); // ERROR E0505: cannot move out of `novel`, it is borrowed
}

// TRY IT: change the field to a String. Which lifetimes can you now delete?
