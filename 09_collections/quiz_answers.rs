// Worked answers for quiz 9: Collections
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Create a vector holding 1, 2 and 3. (Lesson 097)
fn one_two_three() -> Vec<i32> {
    vec![1, 2, 3]
}

// 2. Add the number to the end of the vector you are lent, twice. (Lesson 097)
fn push_twice(numbers: &mut Vec<i32>, n: i32) {
    numbers.push(n);
    numbers.push(n);
}

// 3. Build a vector of the squares of 1 to n, using a for loop. (Lesson 097)
fn squares(n: u32) -> Vec<u32> {
    let mut result = Vec::new();
    for i in 1..=n {
        result.push(i * i);
    }
    result
}

// 4. Remove the first element and answer with it, or None if the vector is
// empty. (Lesson 098)
fn remove_first(numbers: &mut Vec<i32>) -> Option<i32> {
    if numbers.is_empty() { None } else { Some(numbers.remove(0)) }
}

// 5. Insert the number at the front. (Lesson 098)
fn insert_front(numbers: &mut Vec<i32>, n: i32) {
    numbers.insert(0, n);
}

// 6. Add up the lengths of all words. (Lesson 099)
fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

// 7. Add "!" to every word, in place. (Lesson 099)
fn shout_all(words: &mut Vec<String>) {
    for word in words {
        word.push('!');
    }
}

// 8. Sort the numbers from largest to smallest. (Lesson 100)
fn sort_descending(numbers: &mut Vec<i32>) {
    numbers.sort();
    numbers.reverse();
}

// 9. Sort the words by length. Words of equal length should keep their order.
// (Lesson 100)
fn sort_by_length(words: &mut Vec<&str>) {
    words.sort_by_key(|word| word.len());
}

// 10. Remove all negative numbers, in place. (Lesson 101)
fn drop_negatives(numbers: &mut Vec<i32>) {
    numbers.retain(|n| *n >= 0);
}

// 11. Answer with the numbers sorted and without any duplicates. (Lesson 101)
fn sorted_unique(mut numbers: Vec<i32>) -> Vec<i32> {
    numbers.sort();
    numbers.dedup();
    numbers
}

// 12. Move the person at the front of the queue to the back. Do nothing if the
// queue is empty. (Lesson 102)
use std::collections::VecDeque;

fn rotate(queue: &mut VecDeque<String>) {
    if let Some(person) = queue.pop_front() {
        queue.push_back(person);
    }
}

// 13. Remember only the latest three values: add the new one at the back, and
// drop the oldest if there are now more than three. (Lesson 102)
fn remember(recent: &mut VecDeque<i32>, value: i32) {
    recent.push_back(value);
    if recent.len() > 3 {
        recent.pop_front();
    }
}

// 14. Create a map from "one" to 1 and from "two" to 2. (Lesson 103)
use std::collections::HashMap;

fn number_names() -> HashMap<&'static str, i32> {
    let mut map = HashMap::new();
    map.insert("one", 1);
    map.insert("two", 2);
    map
}

// 15. Answer with the price of the item, or 0 if it is not listed. (Lesson
// 103)
fn price_of(prices: &HashMap<&str, u32>, item: &str) -> u32 {
    match prices.get(item) {
        Some(price) => *price,
        None => 0,
    }
}

// 16. Add up all values in the map. (Lesson 103)
fn total_stock(stock: &HashMap<String, u32>) -> u32 {
    let mut total = 0;
    for (_, count) in stock {
        total += count;
    }
    total
}

// 17. Count how often each word appears. (Lesson 104)
fn count_words(text: &str) -> HashMap<&str, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

// 18. Group the words by their first letter, keeping their order. No word is
// empty. (Lesson 104)
fn group_by_letter<'a>(words: &[&'a str]) -> HashMap<char, Vec<&'a str>> {
    let mut groups: HashMap<char, Vec<&str>> = HashMap::new();
    for word in words {
        if let Some(letter) = word.chars().next() {
            groups.entry(letter).or_default().push(word);
        }
    }
    groups
}

// 19. Does any number appear more than once? (Lesson 105)
use std::collections::HashSet;

fn has_duplicates(numbers: &[i32]) -> bool {
    let mut seen = HashSet::new();
    for n in numbers {
        if !seen.insert(n) {
            return true;
        }
    }
    false
}

// 20. How many different letters do both words contain? (Lesson 105)
fn shared_letters(a: &str, b: &str) -> usize {
    let mut in_a = HashSet::new();
    for c in a.chars() {
        in_a.insert(c);
    }
    let mut in_b = HashSet::new();
    for c in b.chars() {
        in_b.insert(c);
    }
    in_a.intersection(&in_b).count()
}

// 21. Count the letters again, but in a map that stays in alphabetical order.
// Produce text like "a2 b1". (Lesson 106)
use std::collections::BTreeMap;

fn letter_report(text: &str) -> String {
    let mut counts = BTreeMap::new();
    for c in text.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }
    let mut parts = Vec::new();
    for (letter, count) in &counts {
        parts.push(format!("{letter}{count}"));
    }
    parts.join(" ")
}

// 22. Answer with the first event at or after the given year, or None. Use
// range. (Lesson 106)
fn next_event(events: &BTreeMap<i32, &'static str>, year: i32) -> Option<&'static str> {
    for (_, event) in events.range(year..) {
        return Some(event);
    }
    None
}

// 23. Answer with the three largest numbers, largest first. There are at least
// three. (Lesson 107)
use std::collections::BinaryHeap;

fn three_largest(numbers: &[i32]) -> Vec<i32> {
    let mut heap = BinaryHeap::new();
    for &n in numbers {
        heap.push(n);
    }
    let mut result = Vec::new();
    while result.len() < 3 {
        if let Some(n) = heap.pop() {
            result.push(n);
        }
    }
    result
}

// 24. Find the positions of two different elements that add up to the target,
// smaller position first. Go through the slice only once, remembering in a map
// where you saw each number. (Lesson 103)
fn two_sum(numbers: &[i32], target: i32) -> Option<(usize, usize)> {
    let mut seen = HashMap::new();
    for (i, n) in numbers.iter().enumerate() {
        if let Some(&earlier) = seen.get(&(target - n)) {
            return Some((earlier, i));
        }
        seen.insert(*n, i);
    }
    None
}

// 25. Are the brackets balanced? Every ( [ and { must be closed by its partner
// in the right order. Use a vector as a stack, and ignore all other
// characters. (Lesson 097)
fn balanced(text: &str) -> bool {
    let mut expected = Vec::new();
    for c in text.chars() {
        match c {
            '(' => expected.push(')'),
            '[' => expected.push(']'),
            '{' => expected.push('}'),
            ')' | ']' | '}' => {
                if expected.pop() != Some(c) {
                    return false;
                }
            }
            _ => {}
        }
    }
    expected.is_empty()
}

// 26. Find the most frequent word. If several are equally frequent, answer
// with the alphabetically first. Answer None for empty text. (Lesson 104)
fn most_frequent(text: &str) -> Option<String> {
    let mut counts = BTreeMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    let mut best = None;
    let mut best_count = 0;
    for (word, count) in counts {
        if count > best_count {
            best = Some(word.to_string());
            best_count = count;
        }
    }
    best
}
