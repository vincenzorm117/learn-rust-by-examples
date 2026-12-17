// Worked answers for quiz 1: Printing
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Produce the text: Hello, world! (Lesson 001)
fn hello() -> String {
    format!("Hello, world!")
}

// 2. Produce the text: Rust is fun (Lesson 001)
fn rust_is_fun() -> String {
    format!("Rust is fun")
}

// 3. Use one {} placeholder to produce "I have 3 cats", with the number passed
// as an argument. (Lesson 003)
fn cats(count: i32) -> String {
    format!("I have {} cats", count)
}

// 4. Use two placeholders to produce text like "Ada likes tea". (Lesson 003)
fn likes(name: &str, drink: &str) -> String {
    format!("{} likes {}", name, drink)
}

// 5. Produce a sum with its answer, like "2 + 3 = 5". Let Rust do the
// addition. (Lesson 003)
fn sum_text(a: i32, b: i32) -> String {
    format!("{} + {} = {}", a, b, a + b)
}

// 6. Use numbered placeholders to say the word three times while passing it
// only once, like "go go go". (Lesson 003)
fn three_times(word: &str) -> String {
    format!("{0} {0} {0}", word)
}

// 7. Use numbered placeholders to produce the two words in reverse order, like
// "world hello". (Lesson 003)
fn reversed(first: &str, second: &str) -> String {
    format!("{1} {0}", first, second)
}

// 8. Produce the number inside literal braces, like "{7}". (Lesson 003)
fn in_braces(n: i32) -> String {
    format!("{{{}}}", n)
}

// 9. Write the names directly inside the placeholders to produce text like
// "Oslo: 4 degrees". (Lesson 004)
fn weather(city: &str, degrees: i32) -> String {
    format!("{city}: {degrees} degrees")
}

// 10. Produce text like "next year: 37", one more than the age given. (Lesson
// 004)
fn next_year(age: i32) -> String {
    format!("next year: {}", age + 1)
}

// 11. Use debug printing to produce the text with its quotes, like "\"hi\"".
// (Lesson 005)
fn quoted(text: &str) -> String {
    format!("{text:?}")
}

// 12. Produce a list of numbers, like "[1, 2, 3]". (Lesson 005)
fn list(numbers: [i32; 3]) -> String {
    format!("{numbers:?}")
}

// 13. Produce the list with one number per line, using the debug format that
// spreads over several lines. (Lesson 005)
fn tall_list(numbers: [i32; 2]) -> String {
    format!("{numbers:#?}")
}

// 14. Right-align the word in 8 columns. (Lesson 006)
fn right(word: &str) -> String {
    format!("{word:>8}")
}

// 15. Left-align the word in 6 columns, followed directly by a | character.
// (Lesson 006)
fn left(word: &str) -> String {
    format!("{word:<6}|")
}

// 16. Centre the word in 9 columns, filling the space with - characters.
// (Lesson 006)
fn centred(word: &str) -> String {
    format!("{word:-^9}")
}

// 17. Pad the number with zeros to 5 digits, like "00042". (Lesson 006)
fn padded(n: i32) -> String {
    format!("{n:05}")
}

// 18. Show the number with exactly two decimals. (Lesson 007)
fn two_decimals(x: f64) -> String {
    format!("{x:.2}")
}

// 19. Produce only the first three characters of the word, using precision.
// (Lesson 007)
fn first_three(word: &str) -> String {
    format!("{word:.3}")
}

// 20. Produce one row of a price list: the item left-aligned in 10 columns,
// then the price right-aligned in 8 columns with two decimals. (Lesson 007)
fn price_row(item: &str, price: f64) -> String {
    format!("{item:<10}{price:>8.2}")
}
