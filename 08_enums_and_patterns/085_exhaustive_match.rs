// 085: match must cover every case
//
// The compiler rejects a `match` that misses a possible value. When you add a
// variant later, it lists every place to update. `_` matches anything left
// over.
//
// Run: ./run 85

enum Light {
    Red,
    Yellow,
    Green,
}

fn main() {
    for light in [Light::Red, Light::Yellow, Light::Green] {
        let action = match light {
            Light::Red => "stop",
            Light::Yellow => "slow down",
            Light::Green => "go",
        };
        println!("{action}");

        // match light { Light::Red => {} } // ERROR E0004: non-exhaustive patterns
    }

    let n = 7;
    match n {
        0 => println!("zero"),
        1 => println!("one"),
        _ => println!("something else"), // numbers need a catch-all
    }
}

// TRY IT: replace `_` with a name such as `other` and print the value it
// caught.
