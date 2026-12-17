// 054: Reaching the value behind a reference with *
//
// `*r` means "the value that `r` refers to". You need it to assign through a
// reference. Method calls and printing follow references automatically, which
// is why earlier lessons did without it.
//
// Run: ./run 54

fn main() {
    let mut n = 10;
    let r = &mut n;
    *r += 1; // change n, not r
    println!("{n}");

    let a = 5;
    let b = &a;
    println!("{}", *b == 5);
    // println!("{}", b == 5); // ERROR E0277: can't compare `&{integer}` with `{integer}`

    let text = String::from("hi");
    let t = &text;
    println!("{}", t.len()); // no * needed for methods
}

// TRY IT: write a function `double(n: &mut i32)` and call it twice on the same
// variable.
