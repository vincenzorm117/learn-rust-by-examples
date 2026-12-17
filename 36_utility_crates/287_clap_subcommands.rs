// 287: clap: subcommands
//
// Tools such as git and cargo have subcommands: `git commit`, `cargo build`,
// each with its own arguments. In clap they are an enum that derives
// Subcommand, with one variant per command. ValueEnum limits an argument to
// a fixed set of words, and global options go on the outer struct.
//
// Run: ./run 287 --help
//      ./run 287 add "buy milk" --priority high
//      ./run 287 -v list --all
//      ./run 287 done 2

use clap::{Parser, Subcommand, ValueEnum};

/// A tiny to-do list (it only prints what it would do).
#[derive(Parser, Debug)]
#[command(version, about)]
struct Cli {
    /// Say more about what happens
    #[arg(short, long, global = true)]
    verbose: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Add a task
    Add {
        text: String,
        #[arg(short, long, value_enum, default_value_t = Priority::Normal)]
        priority: Priority,
    },
    /// List tasks
    List {
        /// Also show finished tasks
        #[arg(long)]
        all: bool,
    },
    /// Mark a task as done
    Done { number: usize },
}

#[derive(ValueEnum, Clone, Copy, Debug)]
enum Priority {
    Low,
    Normal,
    High,
}

fn run(cli: Cli) {
    if cli.verbose {
        println!("(verbose) {cli:?}");
    }
    match cli.command {
        Command::Add { text, priority } => println!("added {text:?} with {priority:?} priority"),
        Command::List { all: true } => println!("listing every task"),
        Command::List { all: false } => println!("listing open tasks"),
        Command::Done { number } => println!("task {number} is done"),
    }
}

fn main() {
    // With no arguments (as with a plain ./run 287), show some examples.
    if std::env::args().len() == 1 {
        for example in [
            vec!["todo", "add", "buy milk", "-p", "high"],
            vec!["todo", "list"],
            vec!["todo", "done", "3", "--verbose"],
            vec!["todo", "add", "x", "--priority", "urgent"],
        ] {
            println!("$ {}", example.join(" "));
            match Cli::try_parse_from(example) {
                Ok(cli) => run(cli),
                Err(error) => print!("{error}"),
            }
        }
        return;
    }
    run(Cli::parse());
}

// TRY IT: add a `remove` subcommand that takes several numbers
// (number: Vec<usize>).
