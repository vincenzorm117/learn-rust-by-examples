// 053: Changing a borrowed value with &mut
//
// `&mut` lends a value with permission to change it. Three places must agree:
// the variable is `mut`, the call says `&mut`, and the parameter's type says
// `&mut`.
//
// Run: ./run 53

fn main() {
    let mut name = String::from("Ada");
    shout(&mut name);
    println!("{name}");

    // let fixed = String::from("Bob"); shout(&mut fixed); // ERROR E0596: not declared as mutable
}

fn shout(text: &mut String) {
    text.push('!');
}

// TRY IT: write a function that empties the string it is lent, using the
// clear() method.
