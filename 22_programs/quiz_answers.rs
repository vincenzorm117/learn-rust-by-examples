// Worked answers for quiz 22: Programs
//
// There is often more than one good answer. If the tests pass, yours is fine.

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
    let mut words = Vec::new();
    let mut ignore_case = false;
    let mut max = None;

    let mut arguments = arguments.iter();
    while let Some(argument) = arguments.next() {
        match *argument {
            "-i" => ignore_case = true,
            "--max" => {
                let number = arguments.next().and_then(|n| n.parse().ok());
                max = Some(number.ok_or("--max needs a number")?);
            }
            option if option.starts_with('-') => return Err(format!("unknown option: {option}")),
            word => words.push(word.to_string()),
        }
    }

    let mut words = words.into_iter();
    let pattern = words.next().ok_or("missing pattern")?;
    let files: Vec<String> = words.collect();
    if files.is_empty() {
        return Err(String::from("missing file"));
    }
    Ok(SearchOptions { pattern, files, ignore_case, max })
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
    let normal = |text: &str| if ignore_case { text.to_lowercase() } else { text.to_string() };
    let pattern = normal(pattern);
    let mut found = 0;
    for (i, line) in input.lines().enumerate() {
        let line = line?;
        if normal(&line).contains(&pattern) {
            writeln!(output, "{}: {line}", i + 1)?;
            found += 1;
        }
    }
    Ok(found)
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
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(error),
        };
        let mut values = BTreeMap::new();
        for line in text.lines() {
            let (key, value) = line.split_once('=').ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, format!("no = in {line:?}"))
            })?;
            values.insert(key.to_string(), value.to_string());
        }
        Ok(Store { path: path.to_path_buf(), values })
    }

    fn save(&self) -> io::Result<()> {
        let mut text = String::new();
        for (key, value) in &self.values {
            text.push_str(&format!("{key}={value}\n"));
        }
        std::fs::write(&self.path, text)
    }
}

// 4. Run a to-do list from commands, one per line: "add TEXT", "done N" and
// "list". The answer holds one line per command: "added 1", "done 1", or for
// list all tasks like "1 [x] buy tea, 2 [ ] cook" ("nothing to do" if there
// are none). Problems give "error: no task 7" or "error: unknown command".
// Ignore empty lines. (Lesson 212)
fn run_todo(commands: &str) -> Vec<String> {
    struct Task {
        text: String,
        done: bool,
    }

    let mut tasks: Vec<Task> = Vec::new();
    let mut output = Vec::new();
    for line in commands.lines().map(|line| line.trim()).filter(|line| !line.is_empty()) {
        let (command, argument) = line.split_once(' ').unwrap_or((line, ""));
        let answer = match (command, argument) {
            ("add", text) if !text.is_empty() => {
                tasks.push(Task { text: text.to_string(), done: false });
                format!("added {}", tasks.len())
            }
            ("done", number) => {
                let index = number.parse::<usize>().ok().and_then(|n| n.checked_sub(1));
                match index.and_then(|i| tasks.get_mut(i)) {
                    Some(task) => {
                        task.done = true;
                        format!("done {number}")
                    }
                    None => format!("error: no task {number}"),
                }
            }
            ("list", "") if tasks.is_empty() => String::from("nothing to do"),
            ("list", "") => {
                let lines: Vec<String> = tasks
                    .iter()
                    .enumerate()
                    .map(|(i, task)| {
                        let mark = if task.done { 'x' } else { ' ' };
                        format!("{} [{mark}] {}", i + 1, task.text)
                    })
                    .collect();
                lines.join(", ")
            }
            _ => String::from("error: unknown command"),
        };
        output.push(answer);
    }
    output
}

// 5. Summarise sales data with the columns product,count,price, where the
// price is in cents. The answer has a line for each product with its total
// count and total income in whole units, like "tea: 5 sold, 12.50", with the
// highest income first (products with equal income in alphabetical order).
// Errors name the line, with the header being line 1: "line 3: expected 3
// columns" or "line 3: bad number". (Lesson 212)
fn sales_report(csv: &str) -> Result<Vec<String>, String> {
    let mut totals: BTreeMap<&str, (u64, u64)> = BTreeMap::new();
    for (i, line) in csv.lines().enumerate().skip(1) {
        let columns: Vec<&str> = line.split(',').map(|column| column.trim()).collect();
        let [product, count, price] = columns[..] else {
            return Err(format!("line {}: expected 3 columns", i + 1));
        };
        let number = |text: &str| {
            text.parse::<u64>().map_err(|_| format!("line {}: bad number", i + 1))
        };
        let (count, price) = (number(count)?, number(price)?);
        let total = totals.entry(product).or_default();
        total.0 += count;
        total.1 += count * price;
    }

    let mut rows: Vec<_> = totals.into_iter().collect();
    rows.sort_by_key(|(_, (_, income))| std::cmp::Reverse(*income)); // keeps A to Z for equals
    Ok(rows
        .into_iter()
        .map(|(product, (count, income))| {
            format!("{product}: {count} sold, {}.{:02}", income / 100, income % 100)
        })
        .collect())
}
