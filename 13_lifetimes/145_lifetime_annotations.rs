// 145: Lifetime annotations
//
// `'a` names a lifetime. The signature below says: the result is valid only
// while both inputs are. Annotations never make anything live longer; they
// describe a relationship that the compiler then checks for every caller.
//
// Run: ./run 145

fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

// The result comes only from `text`, so `prefix` needs no 'a.
fn after<'a>(text: &'a str, prefix: &str) -> &'a str {
    text.strip_prefix(prefix).unwrap_or(text)
}

fn main() {
    let a = String::from("long sentence");
    {
        let b = String::from("word");
        println!("{}", longest(&a, &b));
    }

    // let r; { let b = String::from("x"); r = longest(&a, &b); } println!("{r}"); // ERROR E0597: `b` does not live long enough

    let rest;
    {
        let prefix = String::from("long ");
        rest = after(&a, &prefix);
    }
    println!("{rest}"); // fine, although prefix is gone
}

// TRY IT: annotate `prefix` with 'a too. Which line stops compiling, and why?
