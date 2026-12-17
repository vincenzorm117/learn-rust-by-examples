// Quiz 6: Arrays, slices and strings (lessons 060-072)
//
// Replace each todo!() with your own code, then run: ./quiz 6
// Check just one challenge, such as number 3: ./quiz 6 3
// Worked answers: quizzes/solutions/06_arrays_slices_strings.rs

#![allow(unused)]

// 1. Create an array of the first four even numbers, starting from 2. (Lesson
// 060)
fn first_evens() -> [i32; 4] {
    todo!()
}

// 2. Create an array of one hundred zeros. (Lesson 060)
fn hundred_zeros() -> [u8; 100] {
    todo!()
}

// 3. Swap the first and the last element. (Lesson 060)
fn swap_ends(mut numbers: [i32; 4]) -> [i32; 4] {
    todo!();
    numbers
}

// 4. Answer with the number at this row and column of the grid. (Lesson 060)
fn cell(grid: [[i32; 3]; 2], row: usize, column: usize) -> i32 {
    todo!()
}

// 5. Answer with the last element. It must work for any slice that is not
// empty. (Lesson 061)
fn last(numbers: &[i32]) -> i32 {
    todo!()
}

// 6. Add up all the numbers with a loop. (Lesson 062)
fn sum(numbers: &[i32]) -> i32 {
    todo!()
}

// 7. Find the largest number. The slice is never empty, but all numbers may be
// negative. (Lesson 062)
fn largest(numbers: &[i32]) -> i32 {
    todo!()
}

// 8. How many of the numbers are even? (Lesson 062)
fn count_even(numbers: &[i32]) -> usize {
    todo!()
}

// 9. Answer with the position of the first zero, or with the length if there
// is none. Use enumerate. (Lesson 062)
fn position_of_zero(numbers: &[i32]) -> usize {
    todo!()
}

// 10. Answer with everything except the first and the last element. There are
// always at least two. (Lesson 063)
fn inner_part(numbers: &[i32]) -> &[i32] {
    todo!()
}

// 11. Answer with the first n elements, or with all of them if there are fewer
// than n. (Lesson 063)
fn first_n(numbers: &[i32], n: usize) -> &[i32] {
    todo!()
}

// 12. Answer with the element at the index, or None if there is none. `get`
// gives you a reference; add .copied() to turn it into a number. (Lesson 061)
fn safe_get(numbers: &[i32], index: usize) -> Option<i32> {
    todo!()
}

// 13. Double every number in place. (Lesson 064)
fn double_all(numbers: &mut [i32]) {
    todo!()
}

// 14. Sort only the second half of the slice. Its length is always even.
// (Lesson 064)
fn sort_second_half(numbers: &mut [i32]) {
    todo!()
}

// 15. Reverse the slice in place, without the reverse method. swap(i, j)
// exchanges two elements. (Lesson 064)
fn reverse_in_place(numbers: &mut [i32]) {
    todo!()
}

// 16. Turn the borrowed text into an owned String. (Lesson 065)
fn to_owned_text(text: &str) -> String {
    todo!()
}

// 17. Answer with the first three bytes of the text as a view, without
// copying. The text is ASCII and long enough. (Lesson 065)
fn first_three(text: &str) -> &str {
    todo!()
}

// 18. Is the text longer than 5 bytes? Because the parameter is a &str, the
// tests can pass both literals and Strings. (Lesson 066)
fn is_long(text: &str) -> bool {
    todo!()
}

// 19. Join the words with a space between them, using format!. (Lesson 067)
fn full_name(first: &str, last: &str) -> String {
    todo!()
}

// 20. Build a String from the characters a to e by pushing them in a loop.
// (Lesson 067)
fn a_to_e() -> String {
    todo!()
}

// 21. Produce a line of the given width from the character '='. (Lesson 067)
fn line(width: usize) -> String {
    todo!()
}

// 22. Join the parts with " > " between them. (Lesson 067)
fn path(parts: &[&str]) -> String {
    todo!()
}

// 23. How many characters (not bytes) does the text have? (Lesson 068)
fn character_count(text: &str) -> usize {
    todo!()
}

// 24. Does the text consist only of ASCII characters? Compare two counts, or
// find the method that answers this. (Lesson 068)
fn only_ascii(text: &str) -> bool {
    todo!()
}

// 25. Answer with the first character, or None for empty text. (Lesson 069)
fn first_char(text: &str) -> Option<char> {
    todo!()
}

// 26. Count how often the letter appears in the text. (Lesson 069)
fn count_letter(text: &str, letter: char) -> usize {
    todo!()
}

// 27. Build the text backwards. It may contain characters of any size. (Lesson
// 069)
fn backwards(text: &str) -> String {
    todo!()
}

// 28. Does the file name end in ".rs"? (Lesson 070)
fn is_rust_file(name: &str) -> bool {
    todo!()
}

// 29. Trim the text and turn it into lower case. (Lesson 070)
fn tidy(text: &str) -> String {
    todo!()
}

// 30. Count the words. They may be separated by several spaces. (Lesson 070)
fn word_count(text: &str) -> usize {
    todo!()
}

// 31. Find the longest word. If several are equally long, answer with the
// first. Answer "" if there are none. (Lesson 070)
fn longest_word(text: &str) -> &str {
    todo!()
}

// 32. Parse the text as an i32, after removing the spaces around it. Answer
// with 0 if that fails: .unwrap_or(0) does this. (Lesson 071)
fn number_or_zero(text: &str) -> i32 {
    todo!()
}

// 33. Write the Windows path C:\temp\new as a raw string. (Lesson 072)
fn windows_path() -> &'static str {
    todo!()
}

// 34. Does the text read the same in both directions? Ignore upper and lower
// case, and anything that is not a letter. (Lesson 069)
fn is_palindrome(text: &str) -> bool {
    todo!()
}

// 35. Shorten repeated letters: "aaabcc" becomes "a3b1c2". (Lesson 069)
fn compress(text: &str) -> String {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_first_evens() {
    assert_eq!(first_evens(), [2, 4, 6, 8]);
}

#[test]
fn c02_hundred_zeros() {
    assert_eq!(hundred_zeros(), [0_u8; 100]);
}

#[test]
fn c03_swap_ends() {
    assert_eq!(swap_ends([1, 2, 3, 4]), [4, 2, 3, 1]);
}

#[test]
fn c04_cell() {
    assert_eq!(cell([[1, 2, 3], [4, 5, 6]], 1, 2), 6);
    assert_eq!(cell([[1, 2, 3], [4, 5, 6]], 0, 1), 2);
}

#[test]
fn c05_last() {
    assert_eq!(last(&[1, 2, 3]), 3);
    assert_eq!(last(&[7]), 7);
}

#[test]
fn c06_sum() {
    assert_eq!(sum(&[1, 2, 3]), 6);
    assert_eq!(sum(&[]), 0);
}

#[test]
fn c07_largest() {
    assert_eq!(largest(&[3, 9, 4]), 9);
    assert_eq!(largest(&[-5, -2, -8]), -2);
}

#[test]
fn c08_count_even() {
    assert_eq!(count_even(&[1, 2, 4, 7]), 2);
    assert_eq!(count_even(&[]), 0);
}

#[test]
fn c09_position_of_zero() {
    assert_eq!(position_of_zero(&[5, 0, 0]), 1);
    assert_eq!(position_of_zero(&[5, 6]), 2);
}

#[test]
fn c10_inner_part() {
    assert_eq!(inner_part(&[1, 2, 3, 4]), &[2, 3]);
    assert_eq!(inner_part(&[1, 2]), &[]);
}

#[test]
fn c11_first_n() {
    assert_eq!(first_n(&[1, 2, 3], 2), &[1, 2]);
    assert_eq!(first_n(&[1, 2, 3], 9), &[1, 2, 3]);
}

#[test]
fn c12_safe_get() {
    assert_eq!(safe_get(&[10, 20], 1), Some(20));
    assert_eq!(safe_get(&[10, 20], 2), None);
}

#[test]
fn c13_double_all() {
    let mut v = [1, -2, 3];
    double_all(&mut v);
    assert_eq!(v, [2, -4, 6]);
}

#[test]
fn c14_sort_second_half() {
    let mut v = [9, 1, 8, 2, 7, 3];
    sort_second_half(&mut v);
    assert_eq!(v, [9, 1, 8, 2, 3, 7]);
}

#[test]
fn c15_reverse_in_place() {
    let mut v = [1, 2, 3, 4, 5];
    reverse_in_place(&mut v);
    assert_eq!(v, [5, 4, 3, 2, 1]);
    let mut empty: [i32; 0] = [];
    reverse_in_place(&mut empty);
}

#[test]
fn c16_to_owned_text() {
    assert_eq!(to_owned_text("abc"), "abc");
}

#[test]
fn c17_first_three() {
    assert_eq!(first_three("banana"), "ban");
}

#[test]
fn c18_is_long() {
    assert!(is_long("literal"));
    assert!(!is_long(&String::from("owned")));
}

#[test]
fn c19_full_name() {
    assert_eq!(full_name("Ada", "Lovelace"), "Ada Lovelace");
}

#[test]
fn c20_a_to_e() {
    assert_eq!(a_to_e(), "abcde");
}

#[test]
fn c21_line() {
    assert_eq!(line(5), "=====");
    assert_eq!(line(0), "");
}

#[test]
fn c22_path() {
    assert_eq!(path(&["home", "docs", "rust"]), "home > docs > rust");
    assert_eq!(path(&["home"]), "home");
}

#[test]
fn c23_character_count() {
    assert_eq!(character_count("né🦀"), 3);
    assert_eq!(character_count(""), 0);
}

#[test]
fn c24_only_ascii() {
    assert!(only_ascii("plain"));
    assert!(!only_ascii("café"));
}

#[test]
fn c25_first_char() {
    assert_eq!(first_char("éa"), Some('é'));
    assert_eq!(first_char(""), None);
}

#[test]
fn c26_count_letter() {
    assert_eq!(count_letter("banana", 'a'), 3);
    assert_eq!(count_letter("banana", 'x'), 0);
}

#[test]
fn c27_backwards() {
    assert_eq!(backwards("abc"), "cba");
    assert_eq!(backwards("né"), "én");
}

#[test]
fn c28_is_rust_file() {
    assert!(is_rust_file("main.rs"));
    assert!(!is_rust_file("rs.txt"));
}

#[test]
fn c29_tidy() {
    assert_eq!(tidy("  Hello "), "hello");
}

#[test]
fn c30_word_count() {
    assert_eq!(word_count("the quick  brown fox"), 4);
    assert_eq!(word_count("   "), 0);
}

#[test]
fn c31_longest_word() {
    assert_eq!(longest_word("a quick brown fox"), "quick");
    assert_eq!(longest_word(""), "");
}

#[test]
fn c32_number_or_zero() {
    assert_eq!(number_or_zero(" 42 "), 42);
    assert_eq!(number_or_zero("x"), 0);
}

#[test]
fn c33_windows_path() {
    assert_eq!(windows_path(), "C:\\temp\\new");
}

#[test]
fn c34_is_palindrome() {
    assert!(is_palindrome("A man, a plan, a canal: Panama"));
    assert!(is_palindrome(""));
    assert!(!is_palindrome("Rust"));
}

#[test]
fn c35_compress() {
    assert_eq!(compress("aaabcc"), "a3b1c2");
    assert_eq!(compress("z"), "z1");
    assert_eq!(compress(""), "");
}
