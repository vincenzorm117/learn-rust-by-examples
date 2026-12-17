// 005: Debug printing with {:?}
//
// `{}` is for output meant for users. `{:?}` is for programmers: it shows a
// value the way you might write it in code. Many types support only `{:?}`,
// because they have no single obvious user-facing form.
//
// Run: ./run 5

fn main() {
    let word = "tab:\there";
    println!("{word}");
    println!("{word:?}"); // quotes and escapes are visible

    let numbers = [1, 2, 3];
    println!("{numbers:?}");

    // {:#?} spreads the value over several lines.
    println!("{numbers:#?}");

    // println!("{numbers}"); // ERROR E0277: arrays have no user-facing form
}

// TRY IT: use dbg!(2 * 21); and see what it prints in addition to the value.
