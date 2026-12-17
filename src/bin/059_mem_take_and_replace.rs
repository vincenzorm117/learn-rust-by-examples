// 059: Taking a value out of a &mut
//
// You cannot move a value out through a reference, because that would leave a
// hole behind. `std::mem::replace` swaps in a new value and gives you the old
// one. `take` does the same with an empty value.
//
// Run: ./run 59

fn main() {
    let mut draft = String::from("first draft");
    let sent = send(&mut draft);
    println!("sent: {sent:?}, draft: {draft:?}");

    let old = std::mem::replace(&mut draft, String::from("second"));
    println!("old: {old:?}, draft: {draft:?}");
}

fn send(draft: &mut String) -> String {
    // *draft // <- would try to move out of a reference (error E0507)
    std::mem::take(draft)
}

// TRY IT: use std::mem::swap to exchange the contents of two String variables.
//
// Next: ./quiz 5 (Ownership and borrowing)
