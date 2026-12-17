// 050: Passing a value to a function moves it
//
// Calling a function works like assignment: a `String` argument moves into the
// parameter, and is freed when the function ends unless it is returned.
//
// Run: ./run 50

fn main() {
    let name = String::from("Ada");
    let count = 3;

    consume(name, count);

    println!("{count}"); // an i32 was copied
    // println!("{name}"); // ERROR E0382: borrow of moved value

    // A function can hand ownership back through its return value.
    let text = add_exclamation(String::from("wow"));
    println!("{text}");
}

fn consume(text: String, times: i32) {
    println!("{text} x {times}");
} // `text` is freed here

fn add_exclamation(mut text: String) -> String {
    text.push('!');
    text
}

// TRY IT: keep `name` usable after the call by passing a clone.
