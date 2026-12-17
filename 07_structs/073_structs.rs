// 073: Structs
//
// A struct groups named values into your own type. All fields must be given
// when you create one; there are no default or null fields.
//
// Run: ./run 73

struct Book {
    title: String,
    pages: u32,
}

fn main() {
    let book = Book {
        title: String::from("Dune"),
        pages: 612,
    };
    println!("{} has {} pages", book.title, book.pages);

    // let half = Book { pages: 10 }; // ERROR E0063: missing field `title`
}

// TRY IT: add an `author` field and print it.
