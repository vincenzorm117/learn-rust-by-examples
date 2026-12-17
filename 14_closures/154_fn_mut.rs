// 154: FnMut: closures that change something
//
// A closure that modifies its captured variables is `FnMut`. It can be called
// repeatedly, but the function receiving it must hold it as `mut`.
//
// Run: ./run 154

fn repeat(times: u32, mut action: impl FnMut(u32)) {
    for i in 0..times {
        action(i);
    }
}

// fn only_fn(f: impl Fn()) { f() } fn test() { let mut n = 0; only_fn(|| n += 1); } // ERROR E0594: cannot assign in an `Fn` closure

fn main() {
    let mut total = 0;
    let mut log = Vec::new();

    repeat(4, |i| {
        total += i;
        log.push(i * i);
    });

    println!("{total} {log:?}");

    repeat(2, |i| println!("plain Fn closures work too: {i}"));
}

// TRY IT: use `repeat` to build the string "0-1-2-".
