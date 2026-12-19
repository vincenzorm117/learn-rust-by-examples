// Quiz 36: Popular crates (lessons 282-287)
//
// Replace each todo!() with your own code, then run: ./quiz 36
// Check just one challenge, such as number 3: ./quiz 36 3
// Worked answers: quiz_answers.rs, next to this file
//
// Challenges 7 and 8 have no todo!(): add #[arg] and #[command] attributes
// until their tests pass. Until then they show up as FAILED, not todo.

#![allow(unused)]

use clap::{Parser, Subcommand};
use rand::prelude::*;
use rand::rngs::StdRng;
use rayon::prelude::*;
use regex::Regex;

// 1. Roll `count` six-sided dice with the given generator. (Lesson 282)
fn roll_dice(rng: &mut impl Rng, count: usize) -> Vec<u8> {
    todo!()
}

// 2. The numbers 0 to 51, shuffled by a StdRng seeded with `seed`, so that
// a seed always gives the same deck. (Lesson 282)
fn shuffled_deck(seed: u64) -> Vec<u8> {
    todo!()
}

// 3. Every email address in a text, in order: letters, digits, dots, _ or -
// before the @, then words of letters, digits or - joined by dots, the last
// one at least two letters. (Lesson 283)
fn find_emails(text: &str) -> Vec<String> {
    todo!()
}

// 4. Hide card numbers: four groups of four digits, separated by single
// spaces or dashes, become "**** **** **** " plus the last group. Leave
// everything else alone. (Lessons 283 and 284)
fn mask_cards(text: &str) -> String {
    todo!()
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
    todo!()
}

// 6. Count the words (separated by whitespace) of all the texts together,
// with a rayon parallel iterator. (Lesson 285)
fn count_words(texts: &[String]) -> usize {
    todo!()
}

// 7. Add #[arg] attributes, so that this parses `grep [-i] [-m N] PATTERN
// FILE...`: at least one file is required, -i is --ignore-case, and -m is
// --max-count. (Lesson 286)
#[derive(Parser, Debug, PartialEq)]
struct Grep {
    pattern: String,
    files: Vec<String>,
    ignore_case: bool,
    max_count: Option<usize>,
}

// 8. Add #[arg] attributes, so that this parses `git push [-f] [REMOTE] [BRANCH]`
// and `git pull`. The remote defaults to "origin" and the branch to "main",
// and -f is --force. (Lesson 287)
#[derive(Parser, Debug, PartialEq)]
struct Git {
    #[command(subcommand)] // given: without it, this does not compile
    command: GitCommand,
}

#[derive(Subcommand, Debug, PartialEq)]
enum GitCommand {
    Push { remote: String, branch: String, force: bool },
    Pull,
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_roll_dice() {
    let rolls = roll_dice(&mut StdRng::seed_from_u64(1), 600);
    assert_eq!(rolls.len(), 600);
    for face in 1..=6 {
        let count = rolls.iter().filter(|&&roll| roll == face).count();
        assert!(count > 50, "{face} came up only {count} times");
    }
    assert!(rolls.iter().all(|roll| (1..=6).contains(roll)));
    assert_eq!(roll_dice(&mut StdRng::seed_from_u64(9), 10), roll_dice(&mut StdRng::seed_from_u64(9), 10));
}

#[test]
fn c02_shuffled_deck() {
    let deck = shuffled_deck(7);
    let mut sorted = deck.clone();
    sorted.sort();
    assert_eq!(sorted, (0..52).collect::<Vec<u8>>());
    assert_ne!(deck, sorted, "not shuffled");
    assert_eq!(deck, shuffled_deck(7));
    assert_ne!(deck, shuffled_deck(8));
}

#[test]
fn c03_find_emails() {
    let text = "Write to ada.lovelace@example.co.uk or bo_99@mail-server.org; not to @nobody, x@y or z@site.c.";
    assert_eq!(find_emails(text), ["ada.lovelace@example.co.uk", "bo_99@mail-server.org"]);
    assert!(find_emails("no addresses").is_empty());
}

#[test]
fn c04_mask_cards() {
    assert_eq!(mask_cards("card 4111 1111 1111 1234 ok"), "card **** **** **** 1234 ok");
    assert_eq!(mask_cards("4000-0000-0000-0002, 5555 5555 5555 4444"), "**** **** **** 0002, **** **** **** 4444");
    assert_eq!(mask_cards("call 555 1234"), "call 555 1234");
    assert_eq!(mask_cards("4111  1111 1111 1234"), "4111  1111 1111 1234");
}

#[test]
fn c05_parse_entry() {
    assert_eq!(
        parse_entry("2026-12-01 10:00:07 WARN user=bo action=password-failed"),
        Some(Entry { level: "WARN".into(), user: "bo".into(), action: "password-failed".into() })
    );
    assert_eq!(
        parse_entry("2026-12-01 10:00:01 INFO  user=ada action=login"),
        Some(Entry { level: "INFO".into(), user: "ada".into(), action: "login".into() })
    );
    assert_eq!(parse_entry("garbage"), None);
    assert_eq!(parse_entry("2026-12-01 10:00:07 WARN action=login"), None);
}

#[test]
fn c06_count_words() {
    let texts: Vec<String> = (0..1000).map(|i| "word ".repeat(i % 10)).collect();
    assert_eq!(count_words(&texts), 4500);
    assert_eq!(count_words(&["  two\twords\n".to_string(), String::new()]), 2);
}

#[test]
fn c07_grep() {
    let parsed = Grep::try_parse_from(["grep", "-i", "-m", "5", "todo", "a.rs", "b.rs"]).unwrap();
    assert_eq!(parsed, Grep { pattern: "todo".into(), files: vec!["a.rs".into(), "b.rs".into()], ignore_case: true, max_count: Some(5) });
    let parsed = Grep::try_parse_from(["grep", "fn", "main.rs", "--max-count", "2", "--ignore-case"]).unwrap();
    assert_eq!(parsed.max_count, Some(2));
    assert!(parsed.ignore_case);
    let plain = Grep::try_parse_from(["grep", "x", "f"]).unwrap();
    assert!(!plain.ignore_case && plain.max_count.is_none());
    assert!(Grep::try_parse_from(["grep", "pattern-only"]).is_err(), "a file is required");
    assert!(Grep::try_parse_from(["grep", "-m", "many", "x", "f"]).is_err());
}

#[test]
fn c08_git() {
    let push = |args: &[&str]| Git::try_parse_from(args).map(|git| git.command);
    assert_eq!(push(&["git", "push"]).unwrap(), GitCommand::Push { remote: "origin".into(), branch: "main".into(), force: false });
    assert_eq!(push(&["git", "push", "-f", "upstream"]).unwrap(), GitCommand::Push { remote: "upstream".into(), branch: "main".into(), force: true });
    assert_eq!(push(&["git", "push", "fork", "dev", "--force"]).unwrap(), GitCommand::Push { remote: "fork".into(), branch: "dev".into(), force: true });
    assert_eq!(push(&["git", "pull"]).unwrap(), GitCommand::Pull);
    assert!(push(&["git", "fetch"]).is_err());
}
