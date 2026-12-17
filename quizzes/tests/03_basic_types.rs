// Quiz 3: Basic types (lessons 017-029)
//
// Replace each todo!() with your own code, then run: ./quiz 3
// Check just one challenge, such as number 3: ./quiz 3 3
// Worked answers: quizzes/solutions/03_basic_types.rs
//
// Each challenge is a function, which lessons 030 to 032 explain. The last
// line, written without a semicolon, is its answer.

#![allow(unused)]

// 1. Answer with the largest value a u8 can hold, without typing the number.
// (Lesson 017)
fn largest_u8() -> u8 {
    todo!()
}

// 2. Answer with the smallest i32, without typing the number. (Lesson 017)
fn smallest_i32() -> i32 {
    todo!()
}

// 3. How many bits does a u64 have? Use the constant that every integer type
// has. (Lesson 017)
fn bits_in_u64() -> u32 {
    todo!()
}

// 4. Write one billion with underscores. (Lesson 018)
fn one_billion() -> u32 {
    todo!()
}

// 5. Write 255 as a hexadecimal literal. (Lesson 018)
fn hex_255() -> u32 {
    todo!()
}

// 6. Write 10 as a binary literal. (Lesson 018)
fn binary_ten() -> u32 {
    todo!()
}

// 7. Produce the number in binary, without a prefix. format! works like
// println! but gives the text back. (Lesson 018)
fn to_binary(n: u32) -> String {
    todo!()
}

// 8. Produce the number as a web colour part: two hexadecimal digits, like
// "0a". (Lesson 018)
fn hex_pair(n: u8) -> String {
    todo!()
}

// 9. How many full boxes of 12 can be filled? (Lesson 019)
fn full_boxes(eggs: i32) -> i32 {
    todo!()
}

// 10. How many eggs are left over after filling boxes of 12? (Lesson 019)
fn left_over(eggs: i32) -> i32 {
    todo!()
}

// 11. Is the number even? (Lesson 019)
fn is_even(n: i32) -> bool {
    todo!()
}

// 12. A clock shows hours 0 to 23. Add `change` hours, which may be negative,
// and stay in that range. (Lesson 019)
fn clock(hour: i32, change: i32) -> i32 {
    todo!()
}

// 13. Compute the average of two floats. (Lesson 020)
fn average(a: f64, b: f64) -> f64 {
    todo!()
}

// 14. Convert Celsius to Fahrenheit: times 9, divided by 5, plus 32. (Lesson
// 020)
fn to_fahrenheit(celsius: f64) -> f64 {
    todo!()
}

// 15. The longest side of a right triangle: the square root of a squared plus
// b squared. (Lesson 020)
fn longest_side(a: f64, b: f64) -> f64 {
    todo!()
}

// 16. Is the value NaN? Comparing with == never works for NaN, but there is an
// is_nan method. (Lesson 020)
fn not_a_number(x: f64) -> bool {
    todo!()
}

// 17. You can ride if you are at least 12 and at least 140 cm tall. (Lesson
// 021)
fn can_ride(age: u32, height: u32) -> bool {
    todo!()
}

// 18. It is a day off if it is a weekend or a holiday. (Lesson 021)
fn day_off(weekend: bool, holiday: bool) -> bool {
    todo!()
}

// 19. True when exactly one of the two is true. (Lesson 021)
fn exactly_one(a: bool, b: bool) -> bool {
    todo!()
}

// 20. Answer with the crab emoji as a char. (Lesson 022)
fn crab() -> char {
    todo!()
}

// 21. Turn the letter into upper case. ASCII is enough. (Lesson 022)
fn upper(letter: char) -> char {
    todo!()
}

// 22. How many bytes does this character take up inside a string? (Lesson 022)
fn bytes_needed(c: char) -> usize {
    todo!()
}

// 23. Divide two integers and keep the fraction. (Lesson 023)
fn exact_division(a: i32, b: i32) -> f64 {
    todo!()
}

// 24. Drop the fraction of a float. (Lesson 023)
fn drop_fraction(x: f64) -> i32 {
    todo!()
}

// 25. Answer with the letter at this position of the alphabet: 0 is 'a', 25 is
// 'z'. (Lesson 023)
fn nth_letter(position: u8) -> char {
    todo!()
}

// 26. Answer with 1 for true and 0 for false, without `if`. (Lesson 023)
fn as_number(flag: bool) -> i32 {
    todo!()
}

// 27. Add, but give None if the result does not fit in a u8. (Lesson 025)
fn careful_add(a: u8, b: u8) -> Option<u8> {
    todo!()
}

// 28. Divide, but give None when dividing by zero. (Lesson 025)
fn careful_divide(a: i32, b: i32) -> Option<i32> {
    todo!()
}

// 29. Turn the volume up, stopping at 255. (Lesson 026)
fn volume_up(volume: u8, amount: u8) -> u8 {
    todo!()
}

// 30. Subtract, going round from 0 to 255. (Lesson 026)
fn step_back(value: u8, amount: u8) -> u8 {
    todo!()
}

// 31. Keep only the lowest four bits. (Lesson 027)
fn low_bits(n: u8) -> u8 {
    todo!()
}

// 32. Switch on the bit at this position, where 0 is the lowest. Leave the
// others alone. (Lesson 027)
fn set_bit(n: u8, position: u32) -> u8 {
    todo!()
}

// 33. Swap the two parts of the tuple. (Lesson 028)
fn swap(pair: (i32, char)) -> (char, i32) {
    todo!()
}

// 34. Answer with both the quotient and the remainder of a divided by b.
// (Lesson 028)
fn divide_both(a: i32, b: i32) -> (i32, i32) {
    todo!()
}

// 35. Split a number of seconds into (hours, minutes, seconds). (Lesson 028)
fn split_time(total: u32) -> (u32, u32, u32) {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_largest_u8() {
    assert_eq!(largest_u8(), 255);
}

#[test]
fn c02_smallest_i32() {
    assert_eq!(smallest_i32(), -2147483648);
}

#[test]
fn c03_bits_in_u64() {
    assert_eq!(bits_in_u64(), 64);
}

#[test]
fn c04_one_billion() {
    assert_eq!(one_billion(), 10_u32.pow(9));
}

#[test]
fn c05_hex_255() {
    assert_eq!(hex_255(), 255);
}

#[test]
fn c06_binary_ten() {
    assert_eq!(binary_ten(), 10);
}

#[test]
fn c07_to_binary() {
    assert_eq!(to_binary(5), "101");
    assert_eq!(to_binary(16), "10000");
}

#[test]
fn c08_hex_pair() {
    assert_eq!(hex_pair(10), "0a");
    assert_eq!(hex_pair(255), "ff");
}

#[test]
fn c09_full_boxes() {
    assert_eq!(full_boxes(30), 2);
    assert_eq!(full_boxes(11), 0);
}

#[test]
fn c10_left_over() {
    assert_eq!(left_over(30), 6);
    assert_eq!(left_over(24), 0);
}

#[test]
fn c11_is_even() {
    assert!(is_even(4));
    assert!(!is_even(7));
    assert!(is_even(-2));
}

#[test]
fn c12_clock() {
    assert_eq!(clock(22, 5), 3);
    assert_eq!(clock(1, -3), 22);
}

#[test]
fn c13_average() {
    assert_eq!(average(1.0, 2.0), 1.5);
}

#[test]
fn c14_to_fahrenheit() {
    assert_eq!(to_fahrenheit(100.0), 212.0);
    assert_eq!(to_fahrenheit(-40.0), -40.0);
}

#[test]
fn c15_longest_side() {
    assert_eq!(longest_side(3.0, 4.0), 5.0);
}

#[test]
fn c16_not_a_number() {
    assert!(not_a_number(0.0 / 0.0));
    assert!(!not_a_number(1.0));
}

#[test]
fn c17_can_ride() {
    assert!(can_ride(12, 140));
    assert!(!can_ride(11, 150));
    assert!(!can_ride(30, 139));
}

#[test]
fn c18_day_off() {
    assert!(day_off(true, false));
    assert!(day_off(false, true));
    assert!(!day_off(false, false));
}

#[test]
fn c19_exactly_one() {
    assert!(exactly_one(true, false));
    assert!(!exactly_one(true, true));
    assert!(!exactly_one(false, false));
}

#[test]
fn c20_crab() {
    assert_eq!(crab(), '\u{1f980}');
}

#[test]
fn c21_upper() {
    assert_eq!(upper('q'), 'Q');
    assert_eq!(upper('!'), '!');
}

#[test]
fn c22_bytes_needed() {
    assert_eq!(bytes_needed('a'), 1);
    assert_eq!(bytes_needed('é'), 2);
    assert_eq!(bytes_needed('🦀'), 4);
}

#[test]
fn c23_exact_division() {
    assert_eq!(exact_division(7, 2), 3.5);
}

#[test]
fn c24_drop_fraction() {
    assert_eq!(drop_fraction(3.99), 3);
    assert_eq!(drop_fraction(-3.99), -3);
}

#[test]
fn c25_nth_letter() {
    assert_eq!(nth_letter(0), 'a');
    assert_eq!(nth_letter(25), 'z');
}

#[test]
fn c26_as_number() {
    assert_eq!(as_number(true), 1);
    assert_eq!(as_number(false), 0);
}

#[test]
fn c27_careful_add() {
    assert_eq!(careful_add(200, 55), Some(255));
    assert_eq!(careful_add(200, 56), None);
}

#[test]
fn c28_careful_divide() {
    assert_eq!(careful_divide(9, 3), Some(3));
    assert_eq!(careful_divide(9, 0), None);
}

#[test]
fn c29_volume_up() {
    assert_eq!(volume_up(250, 10), 255);
    assert_eq!(volume_up(10, 10), 20);
}

#[test]
fn c30_step_back() {
    assert_eq!(step_back(0, 1), 255);
    assert_eq!(step_back(9, 4), 5);
}

#[test]
fn c31_low_bits() {
    assert_eq!(low_bits(0b1010_0110), 0b0110);
}

#[test]
fn c32_set_bit() {
    assert_eq!(set_bit(0b0001, 2), 0b0101);
    assert_eq!(set_bit(0b0100, 2), 0b0100);
}

#[test]
fn c33_swap() {
    assert_eq!(swap((1, 'a')), ('a', 1));
}

#[test]
fn c34_divide_both() {
    assert_eq!(divide_both(17, 5), (3, 2));
}

#[test]
fn c35_split_time() {
    assert_eq!(split_time(3661), (1, 1, 1));
    assert_eq!(split_time(59), (0, 0, 59));
    assert_eq!(split_time(86399), (23, 59, 59));
}
