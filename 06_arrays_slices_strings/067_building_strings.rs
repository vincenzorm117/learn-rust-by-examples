// 067: Building up text
//
// `push_str` appends text and `push` appends one `char`. `format!` works like
// `println!` but returns a `String`. `+` also works, but it consumes the left
// side.
//
// Run: ./run 67

fn main() {
    let mut s = String::new();
    s.push_str("abc");
    s.push('d');
    s += "ef";
    println!("{s}");

    let label = format!("{s}-{:03}", 7);
    println!("{label}");

    let joined = s + "!" ; // s is moved into the result
    println!("{joined}");
    // println!("{s}"); // ERROR E0382: borrow of moved value

    println!("{}", "ab".repeat(3));
    println!("{}", ["x", "y", "z"].join(", "));
}

// TRY IT: build "1,2,3,4,5" with a loop, without a trailing comma.
