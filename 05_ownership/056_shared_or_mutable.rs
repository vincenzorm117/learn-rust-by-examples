// 056: Either many readers or one writer
//
// Shared and mutable references to the same value cannot be in use together.
// So while you hold a `&`, the value is guaranteed not to change. This one
// rule prevents many bugs, including data races between threads.
//
// Run: ./run 56

fn main() {
    let mut list = String::from("a");

    let view = &list;
    // list.push('b'); // ERROR E0502: cannot borrow as mutable, also borrowed as immutable
    println!("{view}");

    list.push('b'); // fine now: `view` is not used again
    println!("{list}");
}

// TRY IT: predict whether swapping the last two lines still compiles, then try
// it.
