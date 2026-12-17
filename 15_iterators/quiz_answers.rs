// Worked answers for quiz 15: Iterators
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Answer with the second item, or None. Call next yourself. (Lesson 157)
fn second(numbers: &[i32]) -> Option<&i32> {
    let mut it = numbers.iter();
    it.next();
    it.next()
}

// 2. Set every number to its absolute value, in place. Use iter_mut. (Lesson
// 158)
fn make_absolute(numbers: &mut [i32]) {
    numbers.iter_mut().for_each(|n| *n = n.abs());
}

// 3. Square every number. (Lesson 160)
fn squares(numbers: &[i32]) -> Vec<i32> {
    numbers.iter().map(|n| n * n).collect()
}

// 4. Answer with the length of every word. (Lesson 160)
fn lengths(words: &[&str]) -> Vec<usize> {
    words.iter().map(|word| word.len()).collect()
}

// 5. Keep only the even numbers. (Lesson 161)
fn evens(numbers: &[i32]) -> Vec<i32> {
    numbers.iter().copied().filter(|n| n % 2 == 0).collect()
}

// 6. Keep the words that are longer than `limit` bytes. (Lesson 161)
fn long_words<'a>(words: &[&'a str], limit: usize) -> Vec<&'a str> {
    words.iter().copied().filter(|word| word.len() > limit).collect()
}

// 7. Parse what can be parsed and skip the rest. (Lesson 161)
fn valid_numbers(words: &[&str]) -> Vec<i32> {
    words.iter().filter_map(|word| word.parse().ok()).collect()
}

// 8. Answer with the first n multiples of 3, starting from 3. (Lesson 162)
fn multiples_of_3(n: usize) -> Vec<u32> {
    (1..).map(|i| i * 3).take(n).collect()
}

// 9. Skip the first `page * size` items and take the next `size`. (Lesson 162)
fn page(items: &[i32], page: usize, size: usize) -> Vec<i32> {
    items.iter().copied().skip(page * size).take(size).collect()
}

// 10. Answer with the numbers before the first negative one. (Lesson 162)
fn until_negative(numbers: &[i32]) -> Vec<i32> {
    numbers.iter().copied().take_while(|&n| n >= 0).collect()
}

// 11. Answer with the powers of 2 below the limit, starting from 1. Use
// successors. (Lesson 162)
fn powers_below(limit: u32) -> Vec<u32> {
    std::iter::successors(Some(1), |n| Some(n * 2)).take_while(|&n| n < limit).collect()
}

// 12. Reverse the text. (Lesson 163)
fn reversed(text: &str) -> String {
    text.chars().rev().collect()
}

// 13. Collect the different letters of the text in alphabetical order. (Lesson
// 163)
use std::collections::{BTreeSet, HashMap};

fn letters(text: &str) -> BTreeSet<char> {
    text.chars().filter(|c| c.is_alphabetic()).collect()
}

// 14. Build a map from each word to its length. (Lesson 163)
fn length_map<'a>(words: &[&'a str]) -> HashMap<&'a str, usize> {
    words.iter().map(|word| (*word, word.len())).collect()
}

// 15. Add up the numbers from 1 to n. (Lesson 164)
fn sum_to(n: u32) -> u32 {
    (1..=n).sum()
}

// 16. Compute n factorial. (Lesson 164)
fn factorial(n: u64) -> u64 {
    (1..=n).product()
}

// 17. Compute the average, or give None for an empty slice. (Lesson 164)
fn average(numbers: &[f64]) -> Option<f64> {
    if numbers.is_empty() {
        return None;
    }
    Some(numbers.iter().sum::<f64>() / numbers.len() as f64)
}

// 18. Is any of the words empty? (Lesson 164)
fn any_empty(words: &[&str]) -> bool {
    words.iter().any(|word| word.is_empty())
}

// 19. Is the number prime? Check that no number from 2 to n - 1 divides it.
// (Lesson 164)
fn is_prime(n: u32) -> bool {
    n > 1 && (2..n).all(|d| n % d != 0)
}

// 20. Find the first number above the limit. (Lesson 164)
fn first_above(numbers: &[i32], limit: i32) -> Option<i32> {
    numbers.iter().copied().find(|&n| n > limit)
}

// 21. Find the shortest word. If several are equally short, the first one
// wins. (Lesson 164)
fn shortest<'a>(words: &[&'a str]) -> Option<&'a str> {
    words.iter().copied().min_by_key(|word| word.len())
}

// 22. Use fold to join the words with nothing between them, each in square
// brackets: "[a][b]". (Lesson 165)
fn bracketed(words: &[&str]) -> String {
    words.iter().fold(String::new(), |text, word| text + "[" + word + "]")
}

// 23. Use fold to turn digits into a number: [4, 0, 7] becomes 407. (Lesson
// 165)
fn from_digits(digits: &[u32]) -> u32 {
    digits.iter().fold(0, |number, digit| number * 10 + digit)
}

// 24. Answer with the running totals: [1, 2, 3] gives [1, 3, 6]. (Lesson 165)
fn running_totals(numbers: &[i32]) -> Vec<i32> {
    numbers
        .iter()
        .scan(0, |total, n| {
            *total += n;
            Some(*total)
        })
        .collect()
}

// 25. Multiply the lists pair by pair and add up the results. (Lesson 166)
fn dot_product(a: &[i32], b: &[i32]) -> i32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

// 26. Number the lines, starting from 1: "1: first". (Lesson 166)
fn numbered(lines: &[&str]) -> Vec<String> {
    lines.iter().enumerate().map(|(i, line)| format!("{}: {line}", i + 1)).collect()
}

// 27. Put the header line in front of the other lines. (Lesson 166)
fn with_header<'a>(header: &'a str, lines: &[&'a str]) -> Vec<&'a str> {
    std::iter::once(header).chain(lines.iter().copied()).collect()
}

// 28. Split all lines into words, giving one flat list. (Lesson 167)
fn all_words<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    lines.iter().flat_map(|line| line.split_whitespace()).collect()
}

// 29. Add up the numbers that are present. (Lesson 167)
fn sum_present(numbers: &[Option<i32>]) -> i32 {
    numbers.iter().flatten().sum()
}

// 30. Is the slice sorted from small to large? Use windows. (Lesson 168)
fn is_sorted(numbers: &[i32]) -> bool {
    numbers.windows(2).all(|pair| pair[0] <= pair[1])
}

// 31. Add up each group of `size` numbers. The last group may be smaller.
// (Lesson 168)
fn group_sums(numbers: &[i32], size: usize) -> Vec<i32> {
    numbers.chunks(size).map(|chunk| chunk.iter().sum()).collect()
}

// 32. Separate the numbers into those below the limit and the rest. (Lesson
// 168)
fn split_by_limit(numbers: Vec<i32>, limit: i32) -> (Vec<i32>, Vec<i32>) {
    numbers.into_iter().partition(|&n| n < limit)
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
        if self.next > self.end {
            return None;
        }
        let value = self.next;
        self.next += 2;
        Some(value)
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
        let value = self.a;
        (self.a, self.b) = (self.b, self.a + self.b);
        Some(value)
    }
}

fn even_fibonacci_sum(limit: u64) -> u64 {
    Fibonacci { a: 0, b: 1 }.take_while(|&n| n < limit).filter(|n| n % 2 == 0).sum()
}

// 35. Find the n most frequent words, most frequent first, and alphabetically
// when equally frequent. Ignore upper and lower case. (Lesson 164)
fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    text.split_whitespace()
        .map(|word| word.to_lowercase())
        .for_each(|word| *counts.entry(word).or_default() += 1);
    let mut words: Vec<_> = counts.into_iter().collect();
    words.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    words.into_iter().take(n).collect()
}
