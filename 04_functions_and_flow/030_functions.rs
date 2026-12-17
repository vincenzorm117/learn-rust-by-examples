// 030: Defining functions
//
// `fn` defines a function. Names use lower case with underscores. The order in
// the file does not matter, so `main` can call functions written below it.
//
// Run: ./run 30

fn main() {
    greet();
    greet();
}

fn greet() {
    println!("Hi there");
}

// TRY IT: add a function `say_goodbye` and call it last.
