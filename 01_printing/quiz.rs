// Quiz 1: Printing (lessons 001-008)
//
// Replace each todo!() with your own code, then run: ./quiz 1
// Check just one challenge, such as number 3: ./quiz 1 3
// Worked answers: quiz_answers.rs, next to this file
//
// Each challenge is a function, which lessons 030 to 032 explain. For now,
// just put your code where todo!() is, without a semicolon at the end. Names
// listed in the parentheses after `fn` are values you can use.
//
// So that the tests can see your text, use format! instead of println!. It
// takes exactly the same arguments, but hands the text back instead of
// printing it: format!("{} apples", 3)

#![allow(unused)]

// 1. Produce the text: Hello, world! (Lesson 001)
fn hello() -> String {
    todo!()
}

// 2. Produce the text: Rust is fun (Lesson 001)
fn rust_is_fun() -> String {
    todo!()
}

// 3. Use one {} placeholder to produce "I have 3 cats", with the number passed
// as an argument. (Lesson 003)
fn cats(count: i32) -> String {
    todo!()
}

// 4. Use two placeholders to produce text like "Ada likes tea". (Lesson 003)
fn likes(name: &str, drink: &str) -> String {
    todo!()
}

// 5. Produce a sum with its answer, like "2 + 3 = 5". Let Rust do the
// addition. (Lesson 003)
fn sum_text(a: i32, b: i32) -> String {
    todo!()
}

// 6. Use numbered placeholders to say the word three times while passing it
// only once, like "go go go". (Lesson 003)
fn three_times(word: &str) -> String {
    todo!()
}

// 7. Use numbered placeholders to produce the two words in reverse order, like
// "world hello". (Lesson 003)
fn reversed(first: &str, second: &str) -> String {
    todo!()
}

// 8. Produce the number inside literal braces, like "{7}". (Lesson 003)
fn in_braces(n: i32) -> String {
    todo!()
}

// 9. Write the names directly inside the placeholders to produce text like
// "Oslo: 4 degrees". (Lesson 004)
fn weather(city: &str, degrees: i32) -> String {
    todo!()
}

// 10. Produce text like "next year: 37", one more than the age given. (Lesson
// 004)
fn next_year(age: i32) -> String {
    todo!()
}

// 11. Use debug printing to produce the text with its quotes, like "\"hi\"".
// (Lesson 005)
fn quoted(text: &str) -> String {
    todo!()
}

// 12. Produce a list of numbers, like "[1, 2, 3]". (Lesson 005)
fn list(numbers: [i32; 3]) -> String {
    todo!()
}

// 13. Produce the list with one number per line, using the debug format that
// spreads over several lines. (Lesson 005)
fn tall_list(numbers: [i32; 2]) -> String {
    todo!()
}

// 14. Right-align the word in 8 columns. (Lesson 006)
fn right(word: &str) -> String {
    todo!()
}

// 15. Left-align the word in 6 columns, followed directly by a | character.
// (Lesson 006)
fn left(word: &str) -> String {
    todo!()
}

// 16. Centre the word in 9 columns, filling the space with - characters.
// (Lesson 006)
fn centred(word: &str) -> String {
    todo!()
}

// 17. Pad the number with zeros to 5 digits, like "00042". (Lesson 006)
fn padded(n: i32) -> String {
    todo!()
}

// 18. Show the number with exactly two decimals. (Lesson 007)
fn two_decimals(x: f64) -> String {
    todo!()
}

// 19. Produce only the first three characters of the word, using precision.
// (Lesson 007)
fn first_three(word: &str) -> String {
    todo!()
}

// 20. Produce one row of a price list: the item left-aligned in 10 columns,
// then the price right-aligned in 8 columns with two decimals. (Lesson 007)
fn price_row(item: &str, price: f64) -> String {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_hello() {
    assert_eq!(hello(), "Hello, world!");
}

#[test]
fn c02_rust_is_fun() {
    assert_eq!(rust_is_fun(), "Rust is fun");
}

#[test]
fn c03_cats() {
    assert_eq!(cats(3), "I have 3 cats");
    assert_eq!(cats(12), "I have 12 cats");
}

#[test]
fn c04_likes() {
    assert_eq!(likes("Ada", "tea"), "Ada likes tea");
    assert_eq!(likes("Bob", "milk"), "Bob likes milk");
}

#[test]
fn c05_sum_text() {
    assert_eq!(sum_text(2, 3), "2 + 3 = 5");
    assert_eq!(sum_text(10, -4), "10 + -4 = 6");
}

#[test]
fn c06_three_times() {
    assert_eq!(three_times("go"), "go go go");
    assert_eq!(three_times("la"), "la la la");
}

#[test]
fn c07_reversed() {
    assert_eq!(reversed("hello", "world"), "world hello");
}

#[test]
fn c08_in_braces() {
    assert_eq!(in_braces(7), "{7}");
    assert_eq!(in_braces(42), "{42}");
}

#[test]
fn c09_weather() {
    assert_eq!(weather("Oslo", 4), "Oslo: 4 degrees");
    assert_eq!(weather("Cairo", 35), "Cairo: 35 degrees");
}

#[test]
fn c10_next_year() {
    assert_eq!(next_year(36), "next year: 37");
}

#[test]
fn c11_quoted() {
    assert_eq!(quoted("hi"), "\"hi\"");
    assert_eq!(quoted("a\tb"), "\"a\\tb\"");
}

#[test]
fn c12_list() {
    assert_eq!(list([1, 2, 3]), "[1, 2, 3]");
    assert_eq!(list([0, -5, 9]), "[0, -5, 9]");
}

#[test]
fn c13_tall_list() {
    assert_eq!(tall_list([1, 2]), "[\n    1,\n    2,\n]");
}

#[test]
fn c14_right() {
    assert_eq!(right("cat"), "     cat");
    assert_eq!(right("giraffe"), " giraffe");
}

#[test]
fn c15_left() {
    assert_eq!(left("cat"), "cat   |");
}

#[test]
fn c16_centred() {
    assert_eq!(centred("mid"), "---mid---");
    assert_eq!(centred("x"), "----x----");
}

#[test]
fn c17_padded() {
    assert_eq!(padded(42), "00042");
    assert_eq!(padded(12345), "12345");
}

#[test]
fn c18_two_decimals() {
    assert_eq!(two_decimals(3.14159), "3.14");
    assert_eq!(two_decimals(2.0), "2.00");
}

#[test]
fn c19_first_three() {
    assert_eq!(first_three("banana"), "ban");
    assert_eq!(first_three("hi"), "hi");
}

#[test]
fn c20_price_row() {
    assert_eq!(price_row("tea", 2.5), "tea           2.50");
    assert_eq!(price_row("teapot", 119.999), "teapot      120.00");
}
