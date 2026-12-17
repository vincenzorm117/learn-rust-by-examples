// 018: Ways to write integers
//
// Underscores can go anywhere in a number to make it readable. Prefixes select
// the base. Formatting codes print a number in another base.
//
// Run: ./run 18

fn main() {
    let million = 1_000_000;
    let hex = 0xff;
    let octal = 0o17;
    let binary = 0b1010_0001;
    let byte = b'A'; // the u8 value of an ASCII character
    println!("{million} {hex} {octal} {binary} {byte}");

    println!("{:x} {:X} {:o} {:b}", 255, 255, 255, 255);
    println!("{:#x} {:#010b}", 255, 5); // # adds the prefix
}

// TRY IT: print 2026 in binary, with the 0b prefix.
