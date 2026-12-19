// 283: regex: searching text with patterns
//
// A regular expression describes a set of strings: \d+ is "one or more
// digits", [a-z]+@[a-z.]+ is a rough email address. The `regex` crate
// compiles a pattern once, then matches it quickly, always in time linear
// in the text. Raw strings (r"...") keep backslashes readable.
//
// Compiling is slow compared to matching, so do it once: keep the Regex in
// a variable, or in a LazyLock static (lesson 243).
//
// Run: ./run 283

use regex::Regex;
use std::sync::LazyLock;

static DATE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b\d{4}-\d{2}-\d{2}\b").unwrap());

fn main() {
    let text = "Order 1234 shipped on 2026-03-14, order 98 on 2026-04-01. Call 555-0199.";

    let number = Regex::new(r"\d+").unwrap();
    println!("{}", number.is_match(text));
    println!("{:?}", number.find(text).map(|m| (m.as_str(), m.start())));
    let all: Vec<&str> = number.find_iter(text).map(|m| m.as_str()).collect();
    println!("{all:?}");

    let dates: Vec<&str> = DATE.find_iter(text).map(|m| m.as_str()).collect();
    println!("{dates:?}");

    // Replacing: $0 is the whole match.
    println!("{}", number.replace_all(text, "#"));
    println!("{}", DATE.replace_all(text, "[$0]"));

    // Splitting on a pattern.
    let words: Vec<&str> = Regex::new(r"[\s,;]+").unwrap().split("one, two;three   four").collect();
    println!("{words:?}");

    // A broken pattern is an error, not a panic, when you use the Result.
    // Patterns that come from users need this. (clippy checks literal
    // patterns at compile time, and would refuse "(unclosed" written here.)
    let from_user = String::from("(unclosed");
    match Regex::new(&from_user) {
        Ok(_) => println!("valid?"),
        Err(error) => println!("{}", error.to_string().lines().last().unwrap()),
    }

    // (?i) turns on case-insensitive matching.
    println!("{}", Regex::new(r"(?i)rust").unwrap().find_iter("Rust, RUST and rust").count());
}

// TRY IT: write a pattern that matches hex colours such as #ff8800 and #FFF,
// and test it on a few strings.
