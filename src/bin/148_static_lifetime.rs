// 148: The 'static lifetime
//
// `'static` means valid for the whole run of the program. Text literals have
// it, since they are part of the program file. As a bound, `T: 'static` means
// that the type contains no shorter-lived references, so owned values qualify.
//
// Run: ./run 148

fn day_name(n: u8) -> &'static str {
    match n {
        6 | 7 => "weekend",
        _ => "weekday",
    }
}

fn keep<T: 'static + std::fmt::Debug>(value: T) {
    println!("could be kept forever: {value:?}");
}

fn main() {
    println!("{}", day_name(6));

    keep(String::from("owned"));
    keep("literal");

    let local = 5;
    // keep(&local); // ERROR E0597: `local` does not live long enough
    keep(local);
}

// TRY IT: does a Vec<String> satisfy 'static? And a Vec<&String>? Try both.
