// 158: iter, iter_mut and into_iter
//
// The three ways to loop over a vector from lesson 099 each have a method:
// `iter` lends items, `iter_mut` lends them for changing, and `into_iter`
// gives them away.
//
// Run: ./run 158

fn main() {
    let mut words = vec![String::from("a"), String::from("b")];

    let total: usize = words.iter().map(|w| w.len()).sum(); // w: &String
    println!("{total}");

    words.iter_mut().for_each(|w| w.push('!')); // w: &mut String
    println!("{words:?}");

    let joined: String = words.into_iter().collect(); // moves each String
    println!("{joined}");
    // println!("{words:?}"); // ERROR E0382: borrow of moved value
}

// TRY IT: which of the three would you use to change every number in a vector
// to its absolute value? Do it.
