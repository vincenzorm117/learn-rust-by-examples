// 208: Command-line arguments
//
// `std::env::args()` is an iterator of `String`. The first item is the
// program's own name. Try: ./run 208 Ada 3
//
// Run: ./run 208

use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    println!("{} argument(s): {args:?}", args.len());

    let name = args.first().map_or("stranger", |s| s.as_str());
    let times: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
    for _ in 0..times {
        println!("Hello, {name}");
    }

    // Environment variables work in a similar way.
    match env::var("GREETING_STYLE") {
        Ok(style) => println!("style: {style}"),
        Err(_) => println!("GREETING_STYLE is not set"),
    }
}

// TRY IT: add a --loud flag that prints in upper case.
