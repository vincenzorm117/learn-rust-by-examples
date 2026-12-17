// 069: Going through a string
//
// `.chars()` yields characters and `.bytes()` yields raw bytes.
// `.char_indices()` pairs each character with its byte position, which is the
// kind of number slicing needs.
//
// Run: ./run 69

fn main() {
    let s = "aé!";

    for c in s.chars() {
        print!("[{c}]");
    }
    println!();

    for b in s.bytes() {
        print!("{b} ");
    }
    println!();

    for (position, c) in s.char_indices() {
        println!("{c} starts at byte {position}");
    }

    println!("{:?}", s.chars().nth(1)); // walks from the start
}

// TRY IT: count the vowels in a sentence of your choice.
