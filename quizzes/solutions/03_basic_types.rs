// Worked answers for quiz 3: Basic types
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Answer with the largest value a u8 can hold, without typing the number.
// (Lesson 017)
fn largest_u8() -> u8 {
    u8::MAX
}

// 2. Answer with the smallest i32, without typing the number. (Lesson 017)
fn smallest_i32() -> i32 {
    i32::MIN
}

// 3. How many bits does a u64 have? Use the constant that every integer type
// has. (Lesson 017)
fn bits_in_u64() -> u32 {
    u64::BITS
}

// 4. Write one billion with underscores. (Lesson 018)
fn one_billion() -> u32 {
    1_000_000_000
}

// 5. Write 255 as a hexadecimal literal. (Lesson 018)
fn hex_255() -> u32 {
    0xff
}

// 6. Write 10 as a binary literal. (Lesson 018)
fn binary_ten() -> u32 {
    0b1010
}

// 7. Produce the number in binary, without a prefix. format! works like
// println! but gives the text back. (Lesson 018)
fn to_binary(n: u32) -> String {
    format!("{n:b}")
}

// 8. Produce the number as a web colour part: two hexadecimal digits, like
// "0a". (Lesson 018)
fn hex_pair(n: u8) -> String {
    format!("{n:02x}")
}

// 9. How many full boxes of 12 can be filled? (Lesson 019)
fn full_boxes(eggs: i32) -> i32 {
    eggs / 12
}

// 10. How many eggs are left over after filling boxes of 12? (Lesson 019)
fn left_over(eggs: i32) -> i32 {
    eggs % 12
}

// 11. Is the number even? (Lesson 019)
fn is_even(n: i32) -> bool {
    n % 2 == 0
}

// 12. A clock shows hours 0 to 23. Add `change` hours, which may be negative,
// and stay in that range. (Lesson 019)
fn clock(hour: i32, change: i32) -> i32 {
    (hour + change).rem_euclid(24)
}

// 13. Compute the average of two floats. (Lesson 020)
fn average(a: f64, b: f64) -> f64 {
    (a + b) / 2.0
}

// 14. Convert Celsius to Fahrenheit: times 9, divided by 5, plus 32. (Lesson
// 020)
fn to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

// 15. The longest side of a right triangle: the square root of a squared plus
// b squared. (Lesson 020)
fn longest_side(a: f64, b: f64) -> f64 {
    (a * a + b * b).sqrt()
}

// 16. Is the value NaN? Comparing with == never works for NaN, but there is an
// is_nan method. (Lesson 020)
fn not_a_number(x: f64) -> bool {
    x.is_nan()
}

// 17. You can ride if you are at least 12 and at least 140 cm tall. (Lesson
// 021)
fn can_ride(age: u32, height: u32) -> bool {
    age >= 12 && height >= 140
}

// 18. It is a day off if it is a weekend or a holiday. (Lesson 021)
fn day_off(weekend: bool, holiday: bool) -> bool {
    weekend || holiday
}

// 19. True when exactly one of the two is true. (Lesson 021)
fn exactly_one(a: bool, b: bool) -> bool {
    a != b
}

// 20. Answer with the crab emoji as a char. (Lesson 022)
fn crab() -> char {
    '🦀'
}

// 21. Turn the letter into upper case. ASCII is enough. (Lesson 022)
fn upper(letter: char) -> char {
    letter.to_ascii_uppercase()
}

// 22. How many bytes does this character take up inside a string? (Lesson 022)
fn bytes_needed(c: char) -> usize {
    c.len_utf8()
}

// 23. Divide two integers and keep the fraction. (Lesson 023)
fn exact_division(a: i32, b: i32) -> f64 {
    a as f64 / b as f64
}

// 24. Drop the fraction of a float. (Lesson 023)
fn drop_fraction(x: f64) -> i32 {
    x as i32
}

// 25. Answer with the letter at this position of the alphabet: 0 is 'a', 25 is
// 'z'. (Lesson 023)
fn nth_letter(position: u8) -> char {
    (b'a' + position) as char
}

// 26. Answer with 1 for true and 0 for false, without `if`. (Lesson 023)
fn as_number(flag: bool) -> i32 {
    flag as i32
}

// 27. Add, but give None if the result does not fit in a u8. (Lesson 025)
fn careful_add(a: u8, b: u8) -> Option<u8> {
    a.checked_add(b)
}

// 28. Divide, but give None when dividing by zero. (Lesson 025)
fn careful_divide(a: i32, b: i32) -> Option<i32> {
    a.checked_div(b)
}

// 29. Turn the volume up, stopping at 255. (Lesson 026)
fn volume_up(volume: u8, amount: u8) -> u8 {
    volume.saturating_add(amount)
}

// 30. Subtract, going round from 0 to 255. (Lesson 026)
fn step_back(value: u8, amount: u8) -> u8 {
    value.wrapping_sub(amount)
}

// 31. Keep only the lowest four bits. (Lesson 027)
fn low_bits(n: u8) -> u8 {
    n & 0b1111
}

// 32. Switch on the bit at this position, where 0 is the lowest. Leave the
// others alone. (Lesson 027)
fn set_bit(n: u8, position: u32) -> u8 {
    n | (1 << position)
}

// 33. Swap the two parts of the tuple. (Lesson 028)
fn swap(pair: (i32, char)) -> (char, i32) {
    (pair.1, pair.0)
}

// 34. Answer with both the quotient and the remainder of a divided by b.
// (Lesson 028)
fn divide_both(a: i32, b: i32) -> (i32, i32) {
    (a / b, a % b)
}

// 35. Split a number of seconds into (hours, minutes, seconds). (Lesson 028)
fn split_time(total: u32) -> (u32, u32, u32) {
    let hours = total / 3600;
    let minutes = total % 3600 / 60;
    let seconds = total % 60;
    (hours, minutes, seconds)
}
