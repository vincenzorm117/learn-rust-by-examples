// 165: fold
//
// `fold` combines all items into one value, starting from a value you choose.
// The other reducing methods are special cases of it. `scan` is similar but
// yields each step.
//
// Run: ./run 165

fn main() {
    let sum = [1, 2, 3].iter().fold(0, |total, n| total + n);
    println!("{sum}");

    let text = ["a", "b", "c"].iter().fold(String::new(), |mut text, part| {
        text.push_str(part);
        text.push('/');
        text
    });
    println!("{text}");

    let running: Vec<i32> = [1, 2, 3, 4]
        .iter()
        .scan(0, |total, n| {
            *total += n;
            Some(*total)
        })
        .collect();
    println!("{running:?}");
}

// TRY IT: use fold to find the longest word in a list.
