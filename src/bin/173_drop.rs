// 173: Drop: code that runs on cleanup
//
// `Drop::drop` is called automatically when a value's life ends. Files, locks
// and network connections use it to close themselves. Variables are dropped in
// the reverse of the order they were created.
//
// Run: ./run 173

struct Guard(&'static str);

impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropping {}", self.0);
    }
}

fn main() {
    let _a = Guard("a");
    let _b = Guard("b");
    let c = Guard("c");
    {
        let _inner = Guard("inner");
        println!("inside the block");
    }

    drop(c); // early, through the free function
    // _a.drop(); // ERROR E0040: explicit use of destructor method

    let _ = Guard("underscore"); // `_` keeps nothing: dropped at once
    println!("end of main");
}

// TRY IT: does drop still run when main panics? Add a panic!() at the end and
// see.
