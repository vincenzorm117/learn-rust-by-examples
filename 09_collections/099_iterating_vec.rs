// 099: Three ways to loop over a Vec
//
// `&v` lends each element, `&mut v` lends it for changing, and plain `v` gives
// the elements away and uses up the vector. Use the first unless you need one
// of the others.
//
// Run: ./run 99

fn main() {
    let mut words = vec![String::from("one"), String::from("two")];

    for word in &words {
        println!("{word}"); // word: &String
    }

    for word in &mut words {
        word.push('!'); // word: &mut String
    }

    for word in words {
        println!("{word}"); // word: String
    }

    // println!("{words:?}"); // ERROR E0382: borrow of moved value
}

// TRY IT: try to push to `words` inside the first loop. Which rule from lesson
// 056 forbids it?
