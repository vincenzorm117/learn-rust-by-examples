// 146: When you can leave lifetimes out
//
// Two common cases need no annotation. With one reference parameter, the
// result borrows from it. In a method with `&self`, the result borrows from
// `self`.
//
// Run: ./run 146

// These two signatures mean the same.
fn first_word(text: &str) -> &str {
    text.split(' ').next().unwrap_or("")
}
fn first_word_explicit<'a>(text: &'a str) -> &'a str {
    text.split(' ').next().unwrap_or("")
}

struct Library {
    books: Vec<String>,
}

impl Library {
    // The result borrows from self, not from `start`.
    fn find(&self, start: &str) -> Option<&String> {
        for book in &self.books {
            if book.starts_with(start) {
                return Some(book);
            }
        }
        None
    }
}

fn main() {
    println!("{} {}", first_word("hello world"), first_word_explicit("bye now"));

    let library = Library { books: vec![String::from("Dune"), String::from("Emma")] };
    println!("{:?}", library.find("E"));
}

// TRY IT: write out the full signature of `find` with explicit lifetimes.
