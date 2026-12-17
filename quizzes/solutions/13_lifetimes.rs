// Worked answers for quiz 13: Lifetimes
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Answer with the longer text, or with a if both are equally long. Fix the
// signature as well. (Lesson 145)
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

// 2. This signature needs no lifetimes, since there is only one reference
// going in. Answer with the last word, or "" if there is none. (Lesson 146)
fn last_word(text: &str) -> &str {
    let mut last = "";
    for word in text.split_whitespace() {
        last = word;
    }
    last
}

// 3. Answer with the text from the first `marker` onwards, or with the whole
// text if the marker is missing. The result must borrow only from `text`.
// (Lesson 145)
fn from_marker<'a>(text: &'a str, marker: &str) -> &'a str {
    match text.find(marker) {
        Some(start) => &text[start..],
        None => text,
    }
}

// 4. Answer with a mutable reference to the larger of the two numbers. Fix the
// signature as well. (Lesson 145)
fn larger_mut<'a>(a: &'a mut i32, b: &'a mut i32) -> &'a mut i32 {
    if *a > *b { a } else { b }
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
        Quote { text }
    }

    fn shorten(&self, length: usize) -> Quote<'a> {
        Quote { text: &self.text[..length.min(self.text.len())] }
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

fn parse_person(line: &str) -> Option<Person<'_>> {
    let (name, age) = line.split_once(';')?;
    let age = age.parse().ok()?;
    Some(Person { name, age })
}

// 7. Answer with "small", "medium" or "large" for sizes below 10, below 100,
// and the rest. The result must be usable forever. (Lesson 148)
fn size_name(size: u32) -> &'static str {
    if size < 10 {
        "small"
    } else if size < 100 {
        "medium"
    } else {
        "large"
    }
}

// 8. Find the first title that contains the given text. `self` and `wanted`
// are both references, so think about which one the result borrows from, and
// whether you have to write anything. (Lesson 146)
struct Shelf {
    titles: Vec<String>,
}

impl Shelf {
    fn find(&self, wanted: &str) -> Option<&str> {
        for title in &self.titles {
            if title.contains(wanted) {
                return Some(title);
            }
        }
        None
    }
}

// 9. Answer with the item that has the largest value of `score`. The slice is
// never empty, and the first of equals wins. It should work for every type T.
// (Lesson 149)
fn best_by<'a, T>(items: &'a [T], score: fn(&T) -> u32) -> &'a T {
    let mut best = &items[0];
    for item in items {
        if score(item) > score(best) {
            best = item;
        }
    }
    best
}

// 10. Split the numbers at the first zero, and answer with the parts before
// and after it, without the zero. If there is none, the second part is empty.
// Both parts borrow from the slice. (Lesson 145)
fn split_at_zero(numbers: &[i32]) -> (&[i32], &[i32]) {
    for (i, n) in numbers.iter().enumerate() {
        if *n == 0 {
            return (&numbers[..i], &numbers[i + 1..]);
        }
    }
    (numbers, &[])
}

// 11. A Matcher borrows a text and a word, which may live for different
// lengths of time. Give the struct two lifetimes, so that the result of
// `first` can outlive the word. `first` answers with the matching part of the
// text, ignoring ASCII upper and lower case. (Lesson 149)
struct Matcher<'t, 'w> {
    text: &'t str,
    word: &'w str,
}

impl<'t, 'w> Matcher<'t, 'w> {
    fn first(&self) -> Option<&'t str> {
        let start = self.text.to_ascii_lowercase().find(&self.word.to_ascii_lowercase())?;
        Some(&self.text[start..start + self.word.len()])
    }
}

fn find_match<'t>(text: &'t str, word: &str) -> Option<&'t str> {
    Matcher { text, word }.first()
}

// 12. Complete a tokenizer that hands out the words of a text one by one, as
// views into it. `next_word` gives None at the end. Leave the rest of the text
// in `rest` every time. (Lesson 147)
struct Tokenizer<'a> {
    rest: &'a str,
}

impl<'a> Tokenizer<'a> {
    fn next_word(&mut self) -> Option<&'a str> {
        let text = self.rest.trim_start();
        if text.is_empty() {
            self.rest = text;
            return None;
        }
        let end = text.find(' ').unwrap_or(text.len());
        self.rest = &text[end..];
        Some(&text[..end])
    }
}
