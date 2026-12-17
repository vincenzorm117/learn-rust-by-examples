// Quiz 22: Programs (lessons 208-212)
//
// Replace each todo!() with your own code, then run: ./quiz 22
// Check just one challenge, such as number 3: ./quiz 22 3
// Worked answers: quiz_answers.rs, next to this file
//
// The last quiz: five small tools. Feel free to add functions and types of
// your own. Each could become a real program if you called it from `main` with
// std::env::args() and std::io::stdin().

#![allow(unused)]

// 1. Parse the arguments of a search tool: a pattern, followed by one or more
// file names. The options -i (ignore case) and --max N (N is a number) may
// appear anywhere. The errors are "missing pattern", "missing file", "--max
// needs a number" and "unknown option: -x". (Lesson 208)
#[derive(Debug, PartialEq)]
struct SearchOptions {
    pattern: String,
    files: Vec<String>,
    ignore_case: bool,
    max: Option<usize>,
}

fn parse_arguments(arguments: &[&str]) -> Result<SearchOptions, String> {
    todo!()
}

// 2. Copy the lines that contain the pattern from the input to the output,
// with their line numbers: "3: the line". Answer with how many there were.
// Both can be anything: a file, stdin, or bytes in memory. The line number
// counts all lines, starting from 1. (Lesson 209)
use std::io::{self, BufRead, Write};

fn search(
    input: impl BufRead,
    mut output: impl Write,
    pattern: &str,
    ignore_case: bool,
) -> io::Result<usize> {
    todo!()
}

// 3. A small database in a text file, with one key=value pair per line. `open`
// reads the file, and a missing file means an empty store. `save` writes all
// pairs, sorted by key. Lines without = are an error of the kind InvalidData,
// which io::Error::new(kind, text) creates. (Lesson 210)
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

struct Store {
    path: PathBuf,
    values: BTreeMap<String, String>,
}

impl Store {
    fn open(path: &Path) -> io::Result<Store> {
        todo!()
    }

    fn save(&self) -> io::Result<()> {
        todo!()
    }
}

// 4. Run a to-do list from commands, one per line: "add TEXT", "done N" and
// "list". The answer holds one line per command: "added 1", "done 1", or for
// list all tasks like "1 [x] buy tea, 2 [ ] cook" ("nothing to do" if there
// are none). Problems give "error: no task 7" or "error: unknown command".
// Ignore empty lines. (Lesson 212)
fn run_todo(commands: &str) -> Vec<String> {
    todo!()
}

// 5. Summarise sales data with the columns product,count,price, where the
// price is in cents. The answer has a line for each product with its total
// count and total income in whole units, like "tea: 5 sold, 12.50", with the
// highest income first (products with equal income in alphabetical order).
// Errors name the line, with the header being line 1: "line 3: expected 3
// columns" or "line 3: bad number". (Lesson 212)
fn sales_report(csv: &str) -> Result<Vec<String>, String> {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_parse_arguments() {
    let options = parse_arguments(&["-i", "rust", "a.txt", "--max", "5", "b.txt"]).unwrap();
    assert_eq!(options, SearchOptions { pattern: String::from("rust"), files: vec![String::from("a.txt"), String::from("b.txt")], ignore_case: true, max: Some(5) });
    let options = parse_arguments(&["x", "f"]).unwrap();
    assert_eq!((options.ignore_case, options.max), (false, None));
    let error = |arguments: &[&str]| parse_arguments(arguments).unwrap_err();
    assert_eq!(error(&[]), "missing pattern");
    assert_eq!(error(&["x"]), "missing file");
    assert_eq!(error(&["x", "f", "--max"]), "--max needs a number");
    assert_eq!(error(&["x", "f", "--max", "many"]), "--max needs a number");
    assert_eq!(error(&["x", "-z", "f"]), "unknown option: -z");
}

#[test]
fn c02_search() {
    let text = "Rust is fun\nC is old\ntrust me\n";
    let mut output = Vec::new();
    assert_eq!(search(text.as_bytes(), &mut output, "rust", false).unwrap(), 1);
    assert_eq!(String::from_utf8(output).unwrap(), "3: trust me\n");
    let mut output = Vec::new();
    assert_eq!(search(text.as_bytes(), &mut output, "RUST", true).unwrap(), 2);
    assert_eq!(String::from_utf8(output).unwrap(), "1: Rust is fun\n3: trust me\n");
    assert!(search(&b"\xff\n"[..], Vec::new(), "x", false).is_err(), "invalid UTF-8 is an error");
}

#[test]
fn c03_key_value_store() {
    let path = std::env::temp_dir().join(format!("rust-quiz-{}.txt", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut store = Store::open(&path).expect("a missing file is an empty store");
    assert!(store.values.is_empty());
    store.values.insert(String::from("b"), String::from("2=two"));
    store.values.insert(String::from("a"), String::from("1"));
    store.save().unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "a=1\nb=2=two\n");
    assert_eq!(Store::open(&path).unwrap().values, store.values);
    std::fs::write(&path, "broken\n").unwrap();
    let error = Store::open(&path).err().expect("a line without = is an error");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn c04_run_todo() {
    assert_eq!(run_todo("list\nadd buy tea\nadd cook\n\ndone 1\nlist"), ["nothing to do", "added 1", "added 2", "done 1", "1 [x] buy tea, 2 [ ] cook"]);
    assert_eq!(run_todo("add a\ndone 7\ndone 0\nfly"), ["added 1", "error: no task 7", "error: no task 0", "error: unknown command"]);
}

#[test]
fn c05_sales_report() {
    let csv = "product,count,price\ntea,2,250\ncake,10,199\ntea,3,250\nmilk,1,1250\n";
    assert_eq!(sales_report(csv).unwrap(), ["cake: 10 sold, 19.90", "milk: 1 sold, 12.50", "tea: 5 sold, 12.50"]);
    assert_eq!(sales_report("product,count,price").unwrap(), Vec::<String>::new());
    assert_eq!(sales_report("product,count,price\na,1,1\nb,2"), Err(String::from("line 3: expected 3 columns")));
    assert_eq!(sales_report("product,count,price\na,x,1"), Err(String::from("line 2: bad number")));
}
