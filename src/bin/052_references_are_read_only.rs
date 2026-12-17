// 052: Shared references cannot change the value
//
// A `&` reference is also called a shared reference. You can have any number
// of them at once, and none of them can modify the value.
//
// Run: ./run 52

fn main() {
    let name = String::from("Ada");

    let first = &name;
    let second = &name;
    println!("{first} {second} {name}");
}

// fn shout(text: &String) { text.push('!'); } // ERROR E0596: cannot borrow as mutable

// TRY IT: write a version of `shout` that returns a new String instead. Hint:
// clone first.
