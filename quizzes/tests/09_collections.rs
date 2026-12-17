// Quiz 9: Collections (lessons 097-107)
//
// Replace each todo!() with your own code, then run: ./quiz 9
// Check just one challenge, such as number 3: ./quiz 9 3
// Worked answers: quizzes/solutions/09_collections.rs

#![allow(unused)]

// 1. Create a vector holding 1, 2 and 3. (Lesson 097)
fn one_two_three() -> Vec<i32> {
    todo!()
}

// 2. Add the number to the end of the vector you are lent, twice. (Lesson 097)
fn push_twice(numbers: &mut Vec<i32>, n: i32) {
    todo!()
}

// 3. Build a vector of the squares of 1 to n, using a for loop. (Lesson 097)
fn squares(n: u32) -> Vec<u32> {
    todo!()
}

// 4. Remove the first element and answer with it, or None if the vector is
// empty. (Lesson 098)
fn remove_first(numbers: &mut Vec<i32>) -> Option<i32> {
    todo!()
}

// 5. Insert the number at the front. (Lesson 098)
fn insert_front(numbers: &mut Vec<i32>, n: i32) {
    todo!()
}

// 6. Add up the lengths of all words. (Lesson 099)
fn total_length(words: &Vec<String>) -> usize {
    todo!()
}

// 7. Add "!" to every word, in place. (Lesson 099)
fn shout_all(words: &mut Vec<String>) {
    todo!()
}

// 8. Sort the numbers from largest to smallest. (Lesson 100)
fn sort_descending(numbers: &mut Vec<i32>) {
    todo!()
}

// 9. Sort the words by length. Words of equal length should keep their order.
// (Lesson 100)
fn sort_by_length(words: &mut Vec<&str>) {
    todo!()
}

// 10. Remove all negative numbers, in place. (Lesson 101)
fn drop_negatives(numbers: &mut Vec<i32>) {
    todo!()
}

// 11. Answer with the numbers sorted and without any duplicates. (Lesson 101)
fn sorted_unique(mut numbers: Vec<i32>) -> Vec<i32> {
    todo!()
}

// 12. Move the person at the front of the queue to the back. Do nothing if the
// queue is empty. (Lesson 102)
use std::collections::VecDeque;

fn rotate(queue: &mut VecDeque<String>) {
    todo!()
}

// 13. Remember only the latest three values: add the new one at the back, and
// drop the oldest if there are now more than three. (Lesson 102)
fn remember(recent: &mut VecDeque<i32>, value: i32) {
    todo!()
}

// 14. Create a map from "one" to 1 and from "two" to 2. (Lesson 103)
use std::collections::HashMap;

fn number_names() -> HashMap<&'static str, i32> {
    todo!()
}

// 15. Answer with the price of the item, or 0 if it is not listed. (Lesson
// 103)
fn price_of(prices: &HashMap<&str, u32>, item: &str) -> u32 {
    todo!()
}

// 16. Add up all values in the map. (Lesson 103)
fn total_stock(stock: &HashMap<String, u32>) -> u32 {
    todo!()
}

// 17. Count how often each word appears. (Lesson 104)
fn count_words(text: &str) -> HashMap<&str, u32> {
    todo!()
}

// 18. Group the words by their first letter, keeping their order. No word is
// empty. (Lesson 104)
fn group_by_letter<'a>(words: &[&'a str]) -> HashMap<char, Vec<&'a str>> {
    let mut groups: HashMap<char, Vec<&str>> = HashMap::new();
    todo!();
    groups
}

// 19. Does any number appear more than once? (Lesson 105)
use std::collections::HashSet;

fn has_duplicates(numbers: &[i32]) -> bool {
    todo!()
}

// 20. How many different letters do both words contain? (Lesson 105)
fn shared_letters(a: &str, b: &str) -> usize {
    todo!()
}

// 21. Count the letters again, but in a map that stays in alphabetical order.
// Produce text like "a2 b1". (Lesson 106)
use std::collections::BTreeMap;

fn letter_report(text: &str) -> String {
    todo!()
}

// 22. Answer with the first event at or after the given year, or None. Use
// range. (Lesson 106)
fn next_event(events: &BTreeMap<i32, &'static str>, year: i32) -> Option<&'static str> {
    todo!()
}

// 23. Answer with the three largest numbers, largest first. There are at least
// three. (Lesson 107)
use std::collections::BinaryHeap;

fn three_largest(numbers: &[i32]) -> Vec<i32> {
    todo!()
}

// 24. Find the positions of two different elements that add up to the target,
// smaller position first. Go through the slice only once, remembering in a map
// where you saw each number. (Lesson 103)
fn two_sum(numbers: &[i32], target: i32) -> Option<(usize, usize)> {
    todo!()
}

// 25. Are the brackets balanced? Every ( [ and { must be closed by its partner
// in the right order. Use a vector as a stack, and ignore all other
// characters. (Lesson 097)
fn balanced(text: &str) -> bool {
    todo!()
}

// 26. Find the most frequent word. If several are equally frequent, answer
// with the alphabetically first. Answer None for empty text. (Lesson 104)
fn most_frequent(text: &str) -> Option<String> {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_one_two_three() {
    assert_eq!(one_two_three(), [1, 2, 3]);
}

#[test]
fn c02_push_twice() {
    let mut v = vec![1];
    push_twice(&mut v, 7);
    assert_eq!(v, [1, 7, 7]);
}

#[test]
fn c03_squares() {
    assert_eq!(squares(4), [1, 4, 9, 16]);
    assert_eq!(squares(0), []);
}

#[test]
fn c04_remove_first() {
    let mut v = vec![4, 5];
    assert_eq!(remove_first(&mut v), Some(4));
    assert_eq!(v, [5]);
    assert_eq!(remove_first(&mut Vec::new()), None);
}

#[test]
fn c05_insert_front() {
    let mut v = vec![2, 3];
    insert_front(&mut v, 1);
    assert_eq!(v, [1, 2, 3]);
}

#[test]
fn c06_total_length() {
    assert_eq!(total_length(&vec![String::from("ab"), String::from("cde")]), 5);
}

#[test]
fn c07_shout_all() {
    let mut words = vec![String::from("a"), String::from("b")];
    shout_all(&mut words);
    assert_eq!(words, ["a!", "b!"]);
}

#[test]
fn c08_sort_descending() {
    let mut v = vec![2, 9, 4];
    sort_descending(&mut v);
    assert_eq!(v, [9, 4, 2]);
}

#[test]
fn c09_sort_by_length() {
    let mut words = vec!["pear", "fig", "kiwi", "nut"];
    sort_by_length(&mut words);
    assert_eq!(words, ["fig", "nut", "pear", "kiwi"]);
}

#[test]
fn c10_drop_negatives() {
    let mut v = vec![1, -2, 0, -4];
    drop_negatives(&mut v);
    assert_eq!(v, [1, 0]);
}

#[test]
fn c11_sorted_unique() {
    assert_eq!(sorted_unique(vec![3, 1, 3, 2, 1]), [1, 2, 3]);
}

#[test]
fn c12_rotate() {
    let mut queue = VecDeque::from([String::from("a"), String::from("b"), String::from("c")]);
    rotate(&mut queue);
    assert_eq!(queue, ["b", "c", "a"]);
    rotate(&mut VecDeque::new());
}

#[test]
fn c13_remember() {
    let mut recent = VecDeque::new();
    for i in 1..=5 {
        remember(&mut recent, i);
    }
    assert_eq!(recent, [3, 4, 5]);
}

#[test]
fn c14_number_names() {
    assert_eq!(number_names(), HashMap::from([("one", 1), ("two", 2)]));
}

#[test]
fn c15_price_of() {
    let prices = HashMap::from([("tea", 3)]);
    assert_eq!(price_of(&prices, "tea"), 3);
    assert_eq!(price_of(&prices, "gold"), 0);
}

#[test]
fn c16_total_stock() {
    assert_eq!(total_stock(&HashMap::from([(String::from("a"), 2), (String::from("b"), 5)])), 7);
}

#[test]
fn c17_count_words() {
    assert_eq!(count_words("a b a"), HashMap::from([("a", 2), ("b", 1)]));
}

#[test]
fn c18_group_by_letter() {
    assert_eq!(group_by_letter(&["ant", "bee", "ape"]), HashMap::from([('a', vec!["ant", "ape"]), ('b', vec!["bee"])]));
}

#[test]
fn c19_has_duplicates() {
    assert!(has_duplicates(&[1, 2, 1]));
    assert!(!has_duplicates(&[1, 2, 3]));
}

#[test]
fn c20_shared_letters() {
    assert_eq!(shared_letters("hello", "world"), 2);
    assert_eq!(shared_letters("abc", "xyz"), 0);
}

#[test]
fn c21_letter_report() {
    assert_eq!(letter_report("aba"), "a2 b1");
    assert_eq!(letter_report("zebra"), "a1 b1 e1 r1 z1");
}

#[test]
fn c22_next_event() {
    let events = BTreeMap::from([(1969, "moon"), (2015, "rust")]);
    assert_eq!(next_event(&events, 1969), Some("moon"));
    assert_eq!(next_event(&events, 1970), Some("rust"));
    assert_eq!(next_event(&events, 2016), None);
}

#[test]
fn c23_three_largest() {
    assert_eq!(three_largest(&[4, 9, 1, 7, 8]), [9, 8, 7]);
}

#[test]
fn c24_two_sum() {
    assert_eq!(two_sum(&[2, 7, 11, 15], 9), Some((0, 1)));
    assert_eq!(two_sum(&[3, 3], 6), Some((0, 1)));
    assert_eq!(two_sum(&[3, 4], 6), None);
}

#[test]
fn c25_balanced() {
    assert!(balanced("a(b[c]{d})"));
    assert!(!balanced("(]"));
    assert!(!balanced("(()"));
    assert!(!balanced(")"));
}

#[test]
fn c26_most_frequent() {
    assert_eq!(most_frequent("b a b c"), Some(String::from("b")));
    assert_eq!(most_frequent("z y z y"), Some(String::from("y")));
    assert_eq!(most_frequent(""), None);
}
