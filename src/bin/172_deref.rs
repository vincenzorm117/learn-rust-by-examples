// 172: Deref: acting like a reference
//
// A type that implements `Deref` can be used with `*`, and method calls pass
// through to the inner value. This is why a `&String` works as a `&str` and a
// `&Box<T>` as a `&T`.
//
// Run: ./run 172

use std::ops::Deref;

struct Labelled<T> {
    label: &'static str,
    value: T,
}

impl<T> Deref for Labelled<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

fn shout(text: &str) {
    println!("{}!", text.to_uppercase());
}

fn main() {
    let name = Labelled { label: "name", value: String::from("ada") };

    println!("{}", name.len()); // String's method
    println!("{}", *name == "ada");
    shout(&name); // &Labelled -> &String -> &str
    println!("{}", name.label);

    // name.push('x'); // ERROR E0596: changing it would need DerefMut
}

// TRY IT: implement DerefMut and make the push work.
