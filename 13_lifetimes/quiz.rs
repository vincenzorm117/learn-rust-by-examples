// Quiz 13: Lifetimes (lessons 144-149)
//
// Replace each todo!() with your own code, then run: ./quiz 13
// Check just one challenge, such as number 3: ./quiz 13 3
// Worked answers: quiz_answers.rs, next to this file
//
// Several signatures here have a stand-in return type, &'static str, because
// the correct one is your job. Replace it, and add lifetimes wherever they are
// needed.
//
// The tests are strict about this. If your lifetimes promise too little, the
// tests themselves will not compile, and the error will point into them.

#![allow(unused)]

// 1. Answer with the longer text, or with a if both are equally long. Fix the
// signature as well. (Lesson 145)
fn longer(a: &str, b: &str) -> &'static str {
    todo!()
}

// 2. This signature needs no lifetimes, since there is only one reference
// going in. Answer with the last word, or "" if there is none. (Lesson 146)
fn last_word(text: &str) -> &str {
    todo!()
}

// 3. Answer with the text from the first `marker` onwards, or with the whole
// text if the marker is missing. The result must borrow only from `text`.
// (Lesson 145)
fn from_marker(text: &str, marker: &str) -> &'static str {
    todo!()
}

// 4. Answer with a mutable reference to the larger of the two numbers. Fix the
// signature as well. (Lesson 145)
fn larger_mut(a: &mut i32, b: &mut i32) -> &'static mut i32 {
    todo!()
}

// 5. Complete a struct that borrows its text. `shorten` gives a new Quote with
// only the first `length` bytes (the text is ASCII), still borrowing from the
// original text and not from the first Quote. (Lesson 147)
#[derive(Debug, PartialEq)]
struct Quote<'a> {
    text: &'a str,
}

impl<'a> Quote<'a> {
    fn new(text: &'a str) -> Quote<'a> {
        todo!()
    }

    fn shorten(&self, length: usize) -> Quote<'a> {
        todo!()
    }
}

// 6. Split a line like "Ada;36" into a Person that borrows the name from it.
// Answer None if there is no ; or if the age is not a number. Fix the return
// type as well. (Lesson 147)
#[derive(Debug, PartialEq)]
struct Person<'a> {
    name: &'a str,
    age: u32,
}

fn parse_person(line: &str) -> Option<Person<'static>> {
    todo!()
}

// 7. Answer with "small", "medium" or "large" for sizes below 10, below 100,
// and the rest. The result must be usable forever. (Lesson 148)
fn size_name(size: u32) -> &'static str {
    todo!()
}

// 8. Find the first title that contains the given text. `self` and `wanted`
// are both references, so think about which one the result borrows from, and
// whether you have to write anything. (Lesson 146)
struct Shelf {
    titles: Vec<String>,
}

impl Shelf {
    fn find(&self, wanted: &str) -> Option<&str> {
        todo!()
    }
}

// 9. Answer with the item that has the largest value of `score`. The slice is
// never empty, and the first of equals wins. It should work for every type T.
// (Lesson 149)
fn best_by<'a, T>(items: &'a [T], score: fn(&T) -> u32) -> &'a T {
    todo!()
}

// 10. Split the numbers at the first zero, and answer with the parts before
// and after it, without the zero. If there is none, the second part is empty.
// Both parts borrow from the slice. (Lesson 145)
fn split_at_zero(numbers: &[i32]) -> (&[i32], &[i32]) {
    todo!()
}

// 11. A Matcher borrows a text and a word, which may live for different
// lengths of time. Give the struct two lifetimes, so that the result of
// `first` can outlive the word. `first` answers with the matching part of the
// text, ignoring ASCII upper and lower case. (Lesson 149)
struct Matcher<'a> {
    text: &'a str,
    word: &'a str,
}

impl<'a> Matcher<'a> {
    fn first(&self) -> Option<&'a str> {
        todo!()
    }
}

/// Create a Matcher here and call `first`. Fix this signature too.
fn find_match(text: &str, word: &str) -> Option<&'static str> {
    todo!()
}

// 12. Complete a tokenizer that hands out the words of a text one by one, as
// views into it. `next_word` gives None at the end. Leave the rest of the text
// in `rest` every time. (Lesson 147)
struct Tokenizer<'a> {
    rest: &'a str,
}

impl<'a> Tokenizer<'a> {
    fn next_word(&mut self) -> Option<&'a str> {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_longer() {
    let a = String::from("apple");
    let b = String::from("fig");
    assert_eq!(longer(&a, &b), "apple");
    assert_eq!(longer(&b, &a), "apple");
    assert_eq!(longer("one", "two"), "one");
}

#[test]
fn c02_last_word() {
    assert_eq!(last_word("the quick fox"), "fox");
    assert_eq!(last_word(""), "");
}

#[test]
fn c03_from_marker() {
    let text = String::from("key=value");
    let rest;
    {
        let marker = String::from("=");
        rest = from_marker(&text, &marker);
    } // marker is gone, but rest must still be usable
    assert_eq!(rest, "=value");
    assert_eq!(from_marker("abc", "x"), "abc");
}

#[test]
fn c04_larger_mut() {
    let (mut a, mut b) = (5, 9);
    *larger_mut(&mut a, &mut b) = 0;
    assert_eq!((a, b), (5, 0));
}

#[test]
fn c05_quote_struct() {
    let source = String::from("to be or not");
    let short;
    {
        let quote = Quote::new(&source);
        short = quote.shorten(5);
    } // the first Quote is gone
    assert_eq!(short, Quote { text: "to be" });
    assert_eq!(short.shorten(99).text, "to be");
}

#[test]
fn c06_parse_person() {
    let line = String::from("Ada;36");
    assert_eq!(parse_person(&line), Some(Person { name: "Ada", age: 36 }));
    assert_eq!(parse_person("Ada"), None);
    assert_eq!(parse_person("Ada;old"), None);
}

#[test]
fn c07_size_name() {
    let name: &'static str = size_name(5);
    assert_eq!(name, "small");
    assert_eq!(size_name(10), "medium");
    assert_eq!(size_name(100), "large");
}

#[test]
fn c08_shelf_find() {
    let shelf = Shelf { titles: vec![String::from("Dune"), String::from("Emma")] };
    let found;
    {
        let wanted = String::from("mm");
        found = shelf.find(&wanted);
    }
    assert_eq!(found, Some("Emma"));
    assert_eq!(shelf.find("x"), None);
}

#[test]
fn c09_best_by() {
    fn length(text: &String) -> u32 { text.len() as u32 }
    let words = [String::from("a"), String::from("ccc"), String::from("bbb")];
    assert_eq!(best_by(&words, length), "ccc");
}

#[test]
fn c10_split_at_zero() {
    assert_eq!(split_at_zero(&[1, 2, 0, 3]), (&[1, 2][..], &[3][..]));
    assert_eq!(split_at_zero(&[1, 2]), (&[1, 2][..], &[][..]));
    assert_eq!(split_at_zero(&[0]), (&[][..], &[][..]));
}

#[test]
fn c11_two_lifetimes() {
    let text = String::from("The Quick Fox");
    let found;
    {
        let word = String::from("quick");
        found = find_match(&text, &word);
    }
    assert_eq!(found, Some("Quick"));
    assert_eq!(find_match("abc", "x"), None);
}

#[test]
fn c12_tokenizer() {
    let text = String::from("  one two  three ");
    let mut tokens = Tokenizer { rest: &text };
    let first = tokens.next_word();
    let second = tokens.next_word(); // works only if the results borrow from the text
    assert_eq!((first, second), (Some("one"), Some("two")));
    assert_eq!(tokens.next_word(), Some("three"));
    assert_eq!(tokens.next_word(), None);
}
