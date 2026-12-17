// Worked answers for quiz 36: Popular crates
//
// There is often more than one good answer. If the tests pass, yours is fine.

use clap::{Parser, Subcommand};
use rand::prelude::*;
use rand::rngs::StdRng;
use rayon::prelude::*;
use regex::Regex;

// 1. Roll `count` six-sided dice with the given generator. (Lesson 282)
fn roll_dice(rng: &mut impl Rng, count: usize) -> Vec<u8> {
    (0..count).map(|_| rng.random_range(1..=6)).collect()
}

// 2. The numbers 0 to 51, shuffled by a StdRng seeded with `seed`, so that
// a seed always gives the same deck. (Lesson 282)
fn shuffled_deck(seed: u64) -> Vec<u8> {
    let mut deck: Vec<u8> = (0..52).collect();
    deck.shuffle(&mut StdRng::seed_from_u64(seed));
    deck
}

// 3. Every email address in a text, in order: letters, digits, dots, _ or -
// before the @, then words of letters, digits or - joined by dots, the last
// one at least two letters. (Lesson 283)
fn find_emails(text: &str) -> Vec<String> {
    let email = Regex::new(r"[\w.-]+@(?:[A-Za-z0-9-]+\.)+[A-Za-z]{2,}\b").unwrap();
    email.find_iter(text).map(|found| found.as_str().to_string()).collect()
}

// 4. Hide card numbers: four groups of four digits, separated by single
// spaces or dashes, become "**** **** **** " plus the last group. Leave
// everything else alone. (Lessons 283 and 284)
fn mask_cards(text: &str) -> String {
    let card = Regex::new(r"\b\d{4}[ -]\d{4}[ -]\d{4}[ -](\d{4})\b").unwrap();
    card.replace_all(text, "**** **** **** $1").into_owned()
}

// 5. Read a line such as "2026-12-01 10:00:07 WARN user=bo action=login"
// with named captures. Anything that does not fit answers None. (Lesson 284)
#[derive(Debug, PartialEq)]
struct Entry {
    level: String,
    user: String,
    action: String,
}

fn parse_entry(line: &str) -> Option<Entry> {
    let pattern = Regex::new(r"^\S+ \S+ (?<level>[A-Z]+)\s+user=(?<user>\w+) action=(?<action>[\w-]+)$").unwrap();
    let found = pattern.captures(line)?;
    Some(Entry { level: found["level"].to_string(), user: found["user"].to_string(), action: found["action"].to_string() })
}

// 6. Count the words (separated by whitespace) of all the texts together,
// with a rayon parallel iterator. (Lesson 285)
fn count_words(texts: &[String]) -> usize {
    texts.par_iter().map(|text| text.split_whitespace().count()).sum()
}

// 7. Add #[arg] attributes, so that this parses `grep [-i] [-m N] PATTERN
// FILE...`: at least one file is required, -i is --ignore-case, and -m is
// --max-count. (Lesson 286)
#[derive(Parser, Debug, PartialEq)]
struct Grep {
    pattern: String,
    #[arg(required = true)]
    files: Vec<String>,
    #[arg(short, long)]
    ignore_case: bool,
    #[arg(short, long)]
    max_count: Option<usize>,
}

// 8. Add #[arg] attributes, so that this parses `git push [-f] [REMOTE] [BRANCH]`
// and `git pull`. The remote defaults to "origin" and the branch to "main",
// and -f is --force. (Lesson 287)
#[derive(Parser, Debug, PartialEq)]
struct Git {
    #[command(subcommand)]
    command: GitCommand,
}

#[derive(Subcommand, Debug, PartialEq)]
enum GitCommand {
    Push {
        #[arg(default_value = "origin")]
        remote: String,
        #[arg(default_value = "main")]
        branch: String,
        #[arg(short, long)]
        force: bool,
    },
    Pull,
}
