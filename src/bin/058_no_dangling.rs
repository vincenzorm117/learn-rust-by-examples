// 058: References can never outlive the value
//
// In C you can return a pointer to a local variable and crash later. Rust
// refuses to compile it. The fix is usually to return the value itself, which
// moves it out.
//
// Run: ./run 58

fn main() {
    let text = make_text();
    println!("{text}");

    let outer;
    {
        let inner = 5;
        outer = inner; // copying the number is fine
        // let r; { let x = 5; r = &x; } println!("{r}"); // ERROR E0597: `x` does not live long enough
        println!("{inner}");
    }
    println!("{outer}");
}

fn make_text() -> String {
    String::from("moved out safely")
}

// fn dangling() -> &String { let s = String::new(); &s } // ERROR E0106: missing lifetime specifier

// TRY IT: uncomment `dangling` and read the help text. Lifetimes are covered
// from lesson 144.
