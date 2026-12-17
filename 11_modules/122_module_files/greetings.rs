// Loaded by `mod greetings;` in main.rs.

pub fn hello(name: &str) -> String {
    decorate("Hello", name)
}

pub fn goodbye(name: &str) -> String {
    decorate("Goodbye", name)
}

fn decorate(word: &str, name: &str) -> String {
    format!("{word}, {name}!")
}
