// Quiz 15: Iterators (lessons 157-169)
//
// Replace each todo!() with your own code, then run: ./quiz 15
// Check just one challenge, such as number 3: ./quiz 15 3
// Worked answers: quiz_answers.rs, next to this file
//
// Try to solve these with iterator methods rather than with loops, even where
// a loop would work.

#![allow(unused)]

// 1. Answer with the second item, or None. Call next yourself. (Lesson 157)
fn second(numbers: &[i32]) -> Option<&i32> {
    todo!()
}

// 2. Set every number to its absolute value, in place. Use iter_mut. (Lesson
// 158)
fn make_absolute(numbers: &mut [i32]) {
    todo!()
}

// 3. Square every number. (Lesson 160)
fn squares(numbers: &[i32]) -> Vec<i32> {
    todo!()
}

// 4. Answer with the length of every word. (Lesson 160)
fn lengths(words: &[&str]) -> Vec<usize> {
    todo!()
}

// 5. Keep only the even numbers. (Lesson 161)
fn evens(numbers: &[i32]) -> Vec<i32> {
    todo!()
}

// 6. Keep the words that are longer than `limit` bytes. (Lesson 161)
fn long_words<'a>(words: &[&'a str], limit: usize) -> Vec<&'a str> {
    todo!()
}

// 7. Parse what can be parsed and skip the rest. (Lesson 161)
fn valid_numbers(words: &[&str]) -> Vec<i32> {
    todo!()
}

// 8. Answer with the first n multiples of 3, starting from 3. (Lesson 162)
fn multiples_of_3(n: usize) -> Vec<u32> {
    todo!()
}

// 9. Skip the first `page * size` items and take the next `size`. (Lesson 162)
fn page(items: &[i32], page: usize, size: usize) -> Vec<i32> {
    todo!()
}

// 10. Answer with the numbers before the first negative one. (Lesson 162)
fn until_negative(numbers: &[i32]) -> Vec<i32> {
    todo!()
}

// 11. Answer with the powers of 2 below the limit, starting from 1. Use
// successors. (Lesson 162)
fn powers_below(limit: u32) -> Vec<u32> {
    todo!()
}

// 12. Reverse the text. (Lesson 163)
fn reversed(text: &str) -> String {
    todo!()
}

// 13. Collect the different letters of the text in alphabetical order. (Lesson
// 163)
use std::collections::{BTreeSet, HashMap};

fn letters(text: &str) -> BTreeSet<char> {
    todo!()
}

// 14. Build a map from each word to its length. (Lesson 163)
fn length_map<'a>(words: &[&'a str]) -> HashMap<&'a str, usize> {
    todo!()
}

// 15. Add up the numbers from 1 to n. (Lesson 164)
fn sum_to(n: u32) -> u32 {
    todo!()
}

// 16. Compute n factorial. (Lesson 164)
fn factorial(n: u64) -> u64 {
    todo!()
}

// 17. Compute the average, or give None for an empty slice. (Lesson 164)
fn average(numbers: &[f64]) -> Option<f64> {
    todo!()
}

// 18. Is any of the words empty? (Lesson 164)
fn any_empty(words: &[&str]) -> bool {
    todo!()
}

// 19. Is the number prime? Check that no number from 2 to n - 1 divides it.
// (Lesson 164)
fn is_prime(n: u32) -> bool {
    todo!()
}

// 20. Find the first number above the limit. (Lesson 164)
fn first_above(numbers: &[i32], limit: i32) -> Option<i32> {
    todo!()
}

// 21. Find the shortest word. If several are equally short, the first one
// wins. (Lesson 164)
fn shortest<'a>(words: &[&'a str]) -> Option<&'a str> {
    todo!()
}

// 22. Use fold to join the words with nothing between them, each in square
// brackets: "[a][b]". (Lesson 165)
fn bracketed(words: &[&str]) -> String {
    todo!()
}

// 23. Use fold to turn digits into a number: [4, 0, 7] becomes 407. (Lesson
// 165)
fn from_digits(digits: &[u32]) -> u32 {
    todo!()
}

// 24. Answer with the running totals: [1, 2, 3] gives [1, 3, 6]. (Lesson 165)
fn running_totals(numbers: &[i32]) -> Vec<i32> {
    todo!()
}

// 25. Multiply the lists pair by pair and add up the results. (Lesson 166)
fn dot_product(a: &[i32], b: &[i32]) -> i32 {
    todo!()
}

// 26. Number the lines, starting from 1: "1: first". (Lesson 166)
fn numbered(lines: &[&str]) -> Vec<String> {
    todo!()
}

// 27. Put the header line in front of the other lines. (Lesson 166)
fn with_header<'a>(header: &'a str, lines: &[&'a str]) -> Vec<&'a str> {
    todo!("std::iter::once(x) gives an iterator with a single item")
}

// 28. Split all lines into words, giving one flat list. (Lesson 167)
fn all_words<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    todo!()
}

// 29. Add up the numbers that are present. (Lesson 167)
fn sum_present(numbers: &[Option<i32>]) -> i32 {
    todo!()
}

// 30. Is the slice sorted from small to large? Use windows. (Lesson 168)
fn is_sorted(numbers: &[i32]) -> bool {
    todo!()
}

// 31. Add up each group of `size` numbers. The last group may be smaller.
// (Lesson 168)
fn group_sums(numbers: &[i32], size: usize) -> Vec<i32> {
    todo!()
}

// 32. Separate the numbers into those below the limit and the rest. (Lesson
// 168)
fn split_by_limit(numbers: Vec<i32>, limit: i32) -> (Vec<i32>, Vec<i32>) {
    todo!()
}

// 33. Write an iterator that counts from `next` up to `end`, including `end`,
// in steps of 2. (Lesson 169)
struct EveryOther {
    next: u32,
    end: u32,
}

impl Iterator for EveryOther {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        todo!()
    }
}

// 34. Write an endless iterator over the Fibonacci numbers 0, 1, 1, 2, 3, 5
// and so on. Then add up the even ones below the limit. (Lesson 169)
struct Fibonacci {
    a: u64,
    b: u64,
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        todo!()
    }
}

fn even_fibonacci_sum(limit: u64) -> u64 {
    todo!()
}

// 35. Find the n most frequent words, most frequent first, and alphabetically
// when equally frequent. Ignore upper and lower case. (Lesson 164)
fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_second() {
    assert_eq!(second(&[4, 5, 6]), Some(&5));
    assert_eq!(second(&[4]), None);
}

#[test]
fn c02_make_absolute() {
    let mut v = [-1, 2, -3];
    make_absolute(&mut v);
    assert_eq!(v, [1, 2, 3]);
}

#[test]
fn c03_squares() {
    assert_eq!(squares(&[1, -2, 3]), [1, 4, 9]);
}

#[test]
fn c04_lengths() {
    assert_eq!(lengths(&["a", "bcd"]), [1, 3]);
}

#[test]
fn c05_evens() {
    assert_eq!(evens(&[1, 2, 3, 4]), [2, 4]);
}

#[test]
fn c06_long_words() {
    assert_eq!(long_words(&["a", "bcd", "ef"], 1), ["bcd", "ef"]);
}

#[test]
fn c07_valid_numbers() {
    assert_eq!(valid_numbers(&["1", "x", "3"]), [1, 3]);
}

#[test]
fn c08_multiples_of_3() {
    assert_eq!(multiples_of_3(4), [3, 6, 9, 12]);
    assert_eq!(multiples_of_3(0), []);
}

#[test]
fn c09_page() {
    assert_eq!(page(&[1, 2, 3, 4, 5], 1, 2), [3, 4]);
    assert_eq!(page(&[1, 2, 3, 4, 5], 2, 2), [5]);
}

#[test]
fn c10_until_negative() {
    assert_eq!(until_negative(&[3, 1, -1, 5]), [3, 1]);
}

#[test]
fn c11_powers_below() {
    assert_eq!(powers_below(20), [1, 2, 4, 8, 16]);
    assert_eq!(powers_below(1), []);
}

#[test]
fn c12_reversed() {
    assert_eq!(reversed("abc"), "cba");
}

#[test]
fn c13_letters() {
    assert_eq!(letters("b a, b"), BTreeSet::from(['a', 'b']));
}

#[test]
fn c14_length_map() {
    assert_eq!(length_map(&["a", "bcd"]), HashMap::from([("a", 1), ("bcd", 3)]));
}

#[test]
fn c15_sum_to() {
    assert_eq!(sum_to(100), 5050);
}

#[test]
fn c16_factorial() {
    assert_eq!(factorial(5), 120);
    assert_eq!(factorial(0), 1);
}

#[test]
fn c17_average() {
    assert_eq!(average(&[1.0, 2.0, 6.0]), Some(3.0));
    assert_eq!(average(&[]), None);
}

#[test]
fn c18_any_empty() {
    assert!(any_empty(&["a", ""]));
    assert!(!any_empty(&["a"]));
}

#[test]
fn c19_is_prime() {
    assert!(is_prime(2));
    assert!(is_prime(13));
    assert!(!is_prime(15));
    assert!(!is_prime(1));
}

#[test]
fn c20_first_above() {
    assert_eq!(first_above(&[1, 5, 9], 4), Some(5));
    assert_eq!(first_above(&[1], 4), None);
}

#[test]
fn c21_shortest() {
    assert_eq!(shortest(&["pear", "fig", "nut"]), Some("fig"));
    assert_eq!(shortest(&[]), None);
}

#[test]
fn c22_bracketed() {
    assert_eq!(bracketed(&["a", "b"]), "[a][b]");
    assert_eq!(bracketed(&[]), "");
}

#[test]
fn c23_from_digits() {
    assert_eq!(from_digits(&[4, 0, 7]), 407);
    assert_eq!(from_digits(&[]), 0);
}

#[test]
fn c24_running_totals() {
    assert_eq!(running_totals(&[1, 2, 3]), [1, 3, 6]);
}

#[test]
fn c25_dot_product() {
    assert_eq!(dot_product(&[1, 2, 3], &[4, 5, 6]), 32);
}

#[test]
fn c26_numbered() {
    assert_eq!(numbered(&["first", "second"]), ["1: first", "2: second"]);
}

#[test]
fn c27_with_header() {
    assert_eq!(with_header("top", &["a", "b"]), ["top", "a", "b"]);
}

#[test]
fn c28_all_words() {
    assert_eq!(all_words(&["a b", "", "c"]), ["a", "b", "c"]);
}

#[test]
fn c29_sum_present() {
    assert_eq!(sum_present(&[Some(1), None, Some(5)]), 6);
}

#[test]
fn c30_is_sorted() {
    assert!(is_sorted(&[1, 2, 2, 5]));
    assert!(!is_sorted(&[2, 1]));
    assert!(is_sorted(&[]));
}

#[test]
fn c31_group_sums() {
    assert_eq!(group_sums(&[1, 2, 3, 4, 5], 2), [3, 7, 5]);
}

#[test]
fn c32_split_by_limit() {
    assert_eq!(split_by_limit(vec![5, 1, 8], 5), (vec![1], vec![5, 8]));
}

#[test]
fn c33_every_other() {
    assert_eq!(EveryOther { next: 1, end: 6 }.collect::<Vec<_>>(), [1, 3, 5]);
    assert_eq!(EveryOther { next: 2, end: 4 }.sum::<u32>(), 6);
}

#[test]
fn c34_fibonacci() {
    assert_eq!(Fibonacci { a: 0, b: 1 }.take(7).collect::<Vec<_>>(), [0, 1, 1, 2, 3, 5, 8]);
    assert_eq!(even_fibonacci_sum(100), 44);
}

#[test]
fn c35_top_words() {
    assert_eq!(top_words("the cat The dog cat THE ant", 3), [(String::from("the"), 3), (String::from("cat"), 2), (String::from("ant"), 1)]);
    assert_eq!(top_words("", 3), []);
}
