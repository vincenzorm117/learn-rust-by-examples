// 137: Default values
//
// `Default` gives a type a standard starting value. It can be derived when
// every field has one. With `..Default::default()` you set only the fields
// that differ, which makes up for the lack of optional arguments.
//
// Run: ./run 137

#[derive(Debug, Default)]
struct Options {
    verbose: bool,
    retries: u32,
    name: String,
}

#[derive(Debug, Default)]
enum Level {
    Low,
    #[default]
    Medium,
    High,
}

fn main() {
    println!("{:?}", Options::default());

    let custom = Options { retries: 3, ..Default::default() };
    println!("{} {} {:?}", custom.verbose, custom.retries, custom.name);

    println!("{:?} {:?} {:?}", Level::Low, Level::default(), Level::High);
}

// TRY IT: write `impl Default for Options` by hand so that retries starts at
// 5.
