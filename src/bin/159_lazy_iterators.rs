// 159: Iterators are lazy
//
// Methods such as `map` do no work by themselves. They only describe what to
// do, and nothing happens until something asks for the items. So long chains
// do not build intermediate lists.
//
// Run: ./run 159

fn main() {
    let numbers = [1, 2, 3, 4];

    let doubled = numbers.iter().map(|n| {
        println!("  doubling {n}");
        n * 2
    });
    println!("nothing has happened yet");

    for d in doubled {
        println!("got {d}");
        if d >= 4 {
            break; // 3 and 4 are never doubled
        }
    }
}

// TRY IT: write numbers.iter().map(|n| n * 2); on its own line and read the
// warning.
