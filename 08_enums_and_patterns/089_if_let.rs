// 089: if let
//
// When only one pattern matters, `if let` is shorter than `match`. It can be
// combined with other conditions using `&&`.
//
// Run: ./run 89

fn main() {
    let favourite: Option<&str> = Some("teal");

    if let Some(color) = favourite {
        println!("likes {color}");
    } else {
        println!("no favourite");
    }

    // Further conditions can use what was just matched.
    if let Some(color) = favourite
        && color.len() > 3
    {
        println!("{color} has a long name");
    }
}

// TRY IT: change the value to None, then to Some("red"), and predict the
// output each time.
