// 070: Searching and splitting text
//
// These methods return views into the original text, so nothing is copied
// until you ask for a `String`.
//
// Run: ./run 70

fn main() {
    let line = "  name = Ada Lovelace  ";

    println!("{:?}", line.trim());
    println!("{}", line.contains("Ada"));
    println!("{:?}", line.find('='));
    println!("{}", line.trim().starts_with("name"));
    println!("{:?}", line.split_once('='));

    for word in line.split_whitespace() {
        print!("<{word}>");
    }
    println!();

    println!("{}", line.trim().replace("Ada", "A.").to_uppercase());
}

// TRY IT: split "2026-12-16" on '-' and print each part on its own line.
