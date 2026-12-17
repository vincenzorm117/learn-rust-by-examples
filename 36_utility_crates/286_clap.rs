// 286: clap: command-line arguments, the easy way
//
// Lesson 208 read std::env::args() by hand. clap does it from a struct: each
// field becomes an argument, the doc comments become the help text, and the
// types say how to parse the text. You get --help, --version, error messages
// and defaults for free.
//
// Run: ./run 286 --help
//      ./run 286 Ada --times 3 --shout
//      ./run 286 Ada --times many

use clap::Parser;

/// Greets someone, as often as you like.
#[derive(Parser, Debug)]
#[command(version, about)]
struct Arguments {
    /// Who to greet
    name: String,

    /// How many times
    #[arg(short, long, default_value_t = 1)]
    times: u8,

    /// Use capitals
    #[arg(short, long)]
    shout: bool,

    /// Greeting to use instead of "Hello"
    #[arg(long)]
    greeting: Option<String>,
}

fn main() {
    let arguments = Arguments::parse(); // exits with a message if they do not fit
    println!("{arguments:?}");

    let greeting = arguments.greeting.as_deref().unwrap_or("Hello");
    for _ in 0..arguments.times {
        let line = format!("{greeting}, {}!", arguments.name);
        println!("{}", if arguments.shout { line.to_uppercase() } else { line });
    }

    // parse_from takes the arguments from a list instead, which is how you
    // test a command line. The first item is the program name.
    let test = Arguments::try_parse_from(["greet", "Bo", "-st", "2"]);
    println!("{test:?}");
    let error = Arguments::try_parse_from(["greet"]).unwrap_err();
    println!("{}", error.to_string().lines().next().unwrap());
}

// TRY IT: add `--language en|fr|de` with a #[derive(clap::ValueEnum)] enum,
// and greet in that language.
