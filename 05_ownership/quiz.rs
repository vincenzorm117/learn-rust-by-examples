// Quiz 5: Ownership and borrowing (lessons 045-059)
//
// Replace each todo!() with your own code, then run: ./quiz 5
// Check just one challenge, such as number 3: ./quiz 5 3
// Worked answers: quiz_answers.rs, next to this file

#![allow(unused)]

// 1. Create a String holding "owned". (Lesson 046)
fn make_owned() -> String {
    todo!()
}

// 2. Create a String that can hold at least 50 bytes without growing, and is
// still empty. (Lesson 046)
fn roomy() -> String {
    todo!()
}

// 3. Move `a` into a new variable `b`, and answer with `b`. (Lesson 047)
fn move_it(a: String) -> String {
    todo!()
}

// 4. Answer with two independent copies of the text. (Lesson 048)
fn two_copies(text: String) -> (String, String) {
    todo!()
}

// 5. Answer with the original text, and a copy that has "!" added to the end.
// (Lesson 048)
fn original_and_loud(text: String) -> (String, String) {
    todo!()
}

// 6. Answer with the same point twice. Is a clone needed here? (Lesson 049)
fn same_point_twice(point: (i32, i32)) -> ((i32, i32), (i32, i32)) {
    todo!()
}

// 7. Take ownership of the text, add "!" to it and hand it back. Add `mut`
// where it is needed. (Lesson 050)
fn exclaim(text: String) -> String {
    todo!()
}

// 8. `exclaim` consumes its argument. Call it, but still answer with both the
// original and the changed text. (Lesson 050)
fn keep_both(text: String) -> (String, String) {
    todo!()
}

// 9. Answer with the length of the text you are lent. (Lesson 051)
fn length(text: &String) -> usize {
    todo!()
}

// 10. Call `length` on the text, then answer with the text itself and its
// length. (Lesson 051)
fn with_length(text: String) -> (String, usize) {
    todo!()
}

// 11. Are the two texts equally long? (Lesson 051)
fn same_length(a: &String, b: &String) -> bool {
    todo!()
}

// 12. You may only read the text. Answer with a new String that has "?" added.
// (Lesson 052)
fn as_question(text: &String) -> String {
    todo!()
}

// 13. Add "!" to the end of the text you are lent. (Lesson 053)
fn shout(text: &mut String) {
    todo!()
}

// 14. Create a String "go", call `shout` on it three times, and answer with
// it. (Lesson 053)
fn shout_three_times() -> String {
    todo!()
}

// 15. Replace the contents of the text with "(empty)" if it has no characters.
// Otherwise leave it alone. (Lesson 053)
fn mark_empty(text: &mut String) {
    todo!()
}

// 16. Add 1 to the number you are lent. (Lesson 054)
fn add_one(n: &mut i32) {
    todo!()
}

// 17. Set the number to zero, and answer with the value it had before. (Lesson
// 054)
fn reset(n: &mut i32) -> i32 {
    todo!()
}

// 18. Add the two numbers behind the references. (Lesson 054)
fn add_refs(a: &i32, b: &i32) -> i32 {
    todo!()
}

// 19. Is the number behind the reference positive? (Lesson 054)
fn is_positive(n: &i32) -> bool {
    todo!()
}

// 20. Swap the two numbers, without std::mem::swap. (Lesson 054)
fn swap_numbers(a: &mut i32, b: &mut i32) {
    todo!()
}

// 21. Two changes to one variable: use `add_one` twice on `n`, then answer
// with it. (Lesson 055)
fn add_two(start: i32) -> i32 {
    let mut n = start;
    todo!();
    n
}

// 22. Read the length first, then add it to the text as digits, so "abc"
// becomes "abc3". s.push_str(&format!(...)) adds formatted text. (Lesson 056)
fn append_length(text: &mut String) {
    todo!()
}

// 23. Create the greeting "Hello, NAME" here and hand it over to the caller. A
// reference to it could not outlive this function. (Lesson 058)
fn make_greeting(name: &String) -> String {
    todo!()
}

// 24. Take the text out, leaving an empty String behind. (Lesson 059)
fn take_text(slot: &mut String) -> String {
    todo!()
}

// 25. Put the new text in place, and answer with the old text. Do not clone
// anything. (Lesson 059)
fn exchange(slot: &mut String, new: String) -> String {
    todo!()
}

// 26. Swap the contents of the two texts. std::mem has a function for this.
// (Lesson 059)
fn swap_texts(a: &mut String, b: &mut String) {
    todo!()
}

// 27. Move all text from `from` to the end of `to`, so that `from` ends up
// empty. (Lesson 053)
fn pour(from: &mut String, to: &mut String) {
    todo!()
}

// 28. `best` holds the highest score so far. If `score` beats it, update it
// and answer true. Otherwise answer false. (Lesson 054)
fn update_best(best: &mut u32, score: u32) -> bool {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_make_owned() {
    assert_eq!(make_owned(), "owned");
}

#[test]
fn c02_roomy() {
    let s = roomy();
    assert_eq!(s.len(), 0);
    assert!(s.capacity() >= 50);
}

#[test]
fn c03_move_it() {
    assert_eq!(move_it(String::from("x")), "x");
}

#[test]
fn c04_two_copies() {
    assert_eq!(two_copies(String::from("hi")), (String::from("hi"), String::from("hi")));
}

#[test]
fn c05_original_and_loud() {
    assert_eq!(original_and_loud(String::from("hey")), (String::from("hey"), String::from("hey!")));
}

#[test]
fn c06_same_point_twice() {
    assert_eq!(same_point_twice((1, 2)), ((1, 2), (1, 2)));
}

#[test]
fn c07_exclaim() {
    assert_eq!(exclaim(String::from("wow")), "wow!");
}

#[test]
fn c08_keep_both() {
    assert_eq!(keep_both(String::from("a")), (String::from("a"), String::from("a!")));
}

#[test]
fn c09_length() {
    assert_eq!(length(&String::from("four")), 4);
}

#[test]
fn c10_with_length() {
    assert_eq!(with_length(String::from("abc")), (String::from("abc"), 3));
}

#[test]
fn c11_same_length() {
    assert!(same_length(&String::from("ab"), &String::from("xy")));
    assert!(!same_length(&String::from("ab"), &String::from("x")));
}

#[test]
fn c12_as_question() {
    let s = String::from("really");
    assert_eq!(as_question(&s), "really?");
    assert_eq!(s, "really");
}

#[test]
fn c13_shout() {
    let mut s = String::from("hey");
    shout(&mut s);
    assert_eq!(s, "hey!");
}

#[test]
fn c14_shout_three_times() {
    assert_eq!(shout_three_times(), "go!!!");
}

#[test]
fn c15_mark_empty() {
    let mut s = String::new();
    mark_empty(&mut s);
    assert_eq!(s, "(empty)");
    let mut s = String::from("full");
    mark_empty(&mut s);
    assert_eq!(s, "full");
}

#[test]
fn c16_add_one() {
    let mut n = 4;
    add_one(&mut n);
    assert_eq!(n, 5);
}

#[test]
fn c17_reset() {
    let mut n = 9;
    assert_eq!(reset(&mut n), 9);
    assert_eq!(n, 0);
}

#[test]
fn c18_add_refs() {
    assert_eq!(add_refs(&2, &3), 5);
}

#[test]
fn c19_is_positive() {
    assert!(is_positive(&1));
    assert!(!is_positive(&0));
}

#[test]
fn c20_swap_numbers() {
    let (mut a, mut b) = (1, 2);
    swap_numbers(&mut a, &mut b);
    assert_eq!((a, b), (2, 1));
}

#[test]
fn c21_add_two() {
    assert_eq!(add_two(5), 7);
}

#[test]
fn c22_append_length() {
    let mut s = String::from("abc");
    append_length(&mut s);
    assert_eq!(s, "abc3");
}

#[test]
fn c23_make_greeting() {
    assert_eq!(make_greeting(&String::from("Ada")), "Hello, Ada");
}

#[test]
fn c24_take_text() {
    let mut slot = String::from("note");
    assert_eq!(take_text(&mut slot), "note");
    assert_eq!(slot, "");
}

#[test]
fn c25_exchange() {
    let mut slot = String::from("old");
    assert_eq!(exchange(&mut slot, String::from("new")), "old");
    assert_eq!(slot, "new");
}

#[test]
fn c26_swap_texts() {
    let (mut a, mut b) = (String::from("a"), String::from("b"));
    swap_texts(&mut a, &mut b);
    assert_eq!((a.as_str(), b.as_str()), ("b", "a"));
}

#[test]
fn c27_pour() {
    let (mut a, mut b) = (String::from("cd"), String::from("ab"));
    pour(&mut a, &mut b);
    assert_eq!((a.as_str(), b.as_str()), ("", "abcd"));
}

#[test]
fn c28_update_best() {
    let mut best = 10;
    assert!(update_best(&mut best, 15));
    assert_eq!(best, 15);
    assert!(!update_best(&mut best, 15));
    assert!(!update_best(&mut best, 3));
    assert_eq!(best, 15);
}
