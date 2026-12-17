// 155: FnOnce: closures that can run only once
//
// A closure that gives away a captured value can be called just one time, so
// it is only `FnOnce`. If a function calls its argument at most once, ask for
// `FnOnce`, since every closure satisfies it.
//
// Run: ./run 155

fn run(job: impl FnOnce() -> String) {
    println!("result: {}", job());
    // println!("{}", job()); // ERROR E0382: use of moved value: `job`
}

fn main() {
    let message = String::from("done");
    run(move || message); // moves message out: can happen only once

    // A typical use: compute a fallback only when it is needed.
    let cached: Option<String> = None;
    let value = cached.unwrap_or_else(|| {
        println!("computing...");
        String::from("fresh")
    });
    println!("{value}");
}

// TRY IT: change `cached` to Some(...) and check whether "computing..." is
// printed.
