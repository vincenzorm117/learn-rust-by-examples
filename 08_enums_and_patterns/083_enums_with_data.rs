// 083: Variants can carry data
//
// Each variant may hold its own fields, so one type can describe several
// different shapes of data. This is the biggest difference from enums in C or
// Java, and it replaces many small class hierarchies.
//
// Run: ./run 83

#[derive(Debug)]
#[allow(dead_code)] // the fields are only used for printing here
enum Message {
    Quit,                    // nothing
    Write(String),           // one unnamed value
    Move { x: i32, y: i32 }, // named fields
}

fn main() {
    let messages = [
        Message::Write(String::from("hi")),
        Message::Move { x: 3, y: -1 },
        Message::Quit,
    ];
    for message in &messages {
        println!("{message:?}");
    }
    println!("every Message takes {} bytes", size_of::<Message>());
}

// TRY IT: add a Color variant with three u8 values.
