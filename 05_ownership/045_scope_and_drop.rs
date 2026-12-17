// 045: Values are cleaned up when their owner's scope ends
//
// Every value has exactly one owner, usually a variable. When the owner goes
// out of scope, Rust frees the value immediately. There is no garbage
// collector, and you never free memory by hand.
//
// Run: ./run 45

fn main() {
    let outer = String::from("outer"); // String: text stored on the heap
    {
        let inner = String::from("inner");
        println!("{outer} {inner}");
    } // `inner` is freed right here

    println!("{outer}");
    // println!("{inner}"); // ERROR E0425: not found in this scope

    // drop() ends a value early.
    drop(outer);
    println!("outer has been dropped");
} // anything still owned by main is freed here

// TRY IT: print `outer` after the drop call and read the error. The next
// lessons explain it.
