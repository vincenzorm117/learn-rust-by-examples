// 113: ? with Option
//
// In a function returning `Option`, `?` returns `None` early when a value is
// missing.
//
// Run: ./run 113

fn initials(name: &str) -> Option<String> {
    let (first, last) = name.split_once(' ')?;
    let a = first.chars().next()?;
    let b = last.chars().next()?;
    Some(format!("{a}{b}"))
}

fn main() {
    println!("{:?}", initials("Ada Lovelace"));
    println!("{:?}", initials("Plato"));
    println!("{:?}", initials("Ada "));
}

// TRY IT: return the last character of the second word in a sentence, as an
// Option.
