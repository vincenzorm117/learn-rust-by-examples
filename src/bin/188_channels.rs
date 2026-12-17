// 188: Channels: sending messages between threads
//
// A channel has a sending and a receiving end. Sending moves the value, so two
// threads never hold it at the same time. Looping over the receiver ends once
// every sender has been dropped.
//
// Run: ./run 188

use std::sync::mpsc; // multiple producer, single consumer
use std::thread;

fn main() {
    let (sender, receiver) = mpsc::channel();

    for id in 1..=3 {
        let sender = sender.clone(); // one per thread
        thread::spawn(move || {
            let message = format!("hello from {id}");
            sender.send(message).unwrap();
            // println!("{message}"); // ERROR E0382: borrow of moved value
        });
    }
    drop(sender); // the original; otherwise the loop below waits forever

    let mut messages: Vec<String> = receiver.iter().collect();
    messages.sort(); // arrival order varies
    println!("{messages:?}");
}

// TRY IT: send an enum with variants Progress(u8) and Finished instead of
// text.
