// 140: Supertraits
//
// `trait A: B` means that every type with `A` must also have `B`, so `A`'s
// methods can rely on `B`. It is a requirement, not inheritance.
//
// Run: ./run 140

use std::fmt::Display;

trait Banner: Display {
    fn banner(&self) -> String {
        let text = self.to_string(); // available because of Display
        let line = "=".repeat(text.len());
        format!("{line}\n{text}\n{line}")
    }
}

impl Banner for i32 {}
impl Banner for &str {}

struct Silent;
// impl Banner for Silent {} // ERROR E0277: `Silent` doesn't implement `Display`

fn main() {
    println!("{}", "supertraits".banner());
    println!("{}", 12345.banner());
    let _ = Silent;
}

// TRY IT: make the commented-out impl compile by adding what it needs.
