// Quiz 4: Functions and control flow (lessons 030-044)
//
// Replace each todo!() with your own code, then run: ./quiz 4
// Check just one challenge, such as number 3: ./quiz 4 3
// Worked answers: quizzes/solutions/04_functions_and_flow.rs
//
// From here on, some challenges contain a todo!() where a whole block of code
// belongs. Add as many lines as you like.

#![allow(unused)]

// 1. Write a whole function called `lucky` that takes nothing and answers with
// 7. The function below should call it. (Lesson 030)
// write `lucky` here

fn call_lucky() -> i32 {
    todo!()
}

// 2. Answer with the perimeter of a rectangle. (Lesson 031)
fn perimeter(width: i32, height: i32) -> i32 {
    todo!()
}

// 3. Call `perimeter` from the challenge above to get the perimeter of a
// square. (Lesson 031)
fn square_perimeter(side: i32) -> i32 {
    todo!()
}

// 4. Cube the number. (Lesson 032)
fn cube(n: i32) -> i32 {
    todo!()
}

// 5. Answer with the sum and the product, as a tuple. (Lesson 032)
fn sum_and_product(a: i32, b: i32) -> (i32, i32) {
    todo!()
}

// 6. Use `return` to leave early with 0 if b is 0. Otherwise answer with a /
// b. (Lesson 032)
fn divide_or_zero(a: i32, b: i32) -> i32 {
    todo!()
}

// 7. Give `area` the value of a block that creates a width of 4 and a height
// of 6, then multiplies them. (Lesson 033)
fn block_area() -> i32 {
    let area = todo!();
    area
}

// 8. Answer with the larger number, using if and not a method. (Lesson 035)
fn larger(a: i32, b: i32) -> i32 {
    todo!()
}

// 9. Answer with "even" or "odd". (Lesson 035)
fn parity(n: i32) -> &'static str {
    todo!()
}

// 10. Answer with "cold" below 10 degrees, "hot" above 25, and "mild"
// otherwise. (Lesson 034)
fn feels(degrees: i32) -> &'static str {
    todo!()
}

// 11. Keep the number between low and high: answer with low if it is too small
// and high if it is too large. (Lesson 035)
fn keep_between(n: i32, low: i32, high: i32) -> i32 {
    todo!()
}

// 12. A year is a leap year if it divides by 4, except for centuries, which
// must divide by 400. (Lesson 034)
fn is_leap(year: u32) -> bool {
    todo!()
}

// 13. Use `loop` to double n until it is over 100, then answer with it. Always
// double at least once. (Lesson 036)
fn double_past_100(start: i32) -> i32 {
    let mut n = start;
    todo!();
    n
}

// 14. Find the first multiple of 7 that is greater than n (which is not
// negative). Let `break` carry the answer out of the loop. (Lesson 037)
fn next_multiple_of_7(n: i32) -> i32 {
    let mut candidate = 0;
    todo!()
}

// 15. Count the digits of a positive number, by dividing by 10 in a while
// loop. (Lesson 038)
fn count_digits(number: u32) -> u32 {
    let mut n = number;
    let mut digits = 0;
    todo!();
    digits
}

// 16. Add up the digits of the number. (Lesson 038)
fn digit_sum(number: u32) -> u32 {
    todo!()
}

// 17. Find the greatest common divisor: while b is not 0, replace (a, b) with
// (b, a % b). Then a is the answer. (Lesson 038)
fn gcd(first: u32, second: u32) -> u32 {
    todo!()
}

// 18. How many years until savings at least double, if they grow by 10% at the
// end of every year? Start from 100.0. (Lesson 038)
fn years_to_double() -> u32 {
    todo!()
}

// 19. Add up the numbers from 0 up to but not including n. (Lesson 039)
fn sum_below(n: u32) -> u32 {
    let mut total = 0;
    todo!();
    total
}

// 20. Raise base to a power by multiplying in a loop, without using pow.
// (Lesson 039)
fn power(base: i32, exponent: u32) -> i32 {
    todo!()
}

// 21. Multiply all numbers from 1 to n, including n. (Lesson 040)
fn factorial(n: u64) -> u64 {
    todo!()
}

// 22. Add up the squares of 1 to n, including n. (Lesson 040)
fn sum_of_squares(n: u32) -> u32 {
    todo!()
}

// 23. How many numbers from 1 to n divide n without a remainder? (Lesson 040)
fn count_divisors(n: u32) -> u32 {
    todo!()
}

// 24. A prime is greater than 1 and divides only by 1 and itself. You may call
// `count_divisors`. (Lesson 040)
fn is_prime(n: u32) -> bool {
    todo!()
}

// 25. Produce a countdown like "3 2 1 go" in the String. s.push_str(...) adds
// text to the end of a String. (Lesson 041)
fn countdown(from: u32) -> String {
    let mut s = String::new();
    todo!(); // hint: s.push_str(&format!("{i} "));
    s
}

// 26. Add up every fifth number, starting from 0 and staying below n: 0, 5, 10
// and so on. Use step_by. (Lesson 041)
fn sum_of_fives(n: usize) -> usize {
    todo!()
}

// 27. Add up 1 to n, but use `continue` to skip the multiples of 3. (Lesson
// 042)
fn sum_without_threes(n: u32) -> u32 {
    todo!()
}

// 28. FizzBuzz for one number: "Fizz" for multiples of 3, "Buzz" for multiples
// of 5, "FizzBuzz" for both, and otherwise the number itself as text. (Lesson
// 042)
fn fizz_buzz(n: u32) -> String {
    todo!()
}

// 29. Find a, b and c, all from 1 to 20 with a < b < c, where a*a + b*b == c*c
// and a + b + c == total. Leave all the loops with one labelled break. Answer
// (0, 0, 0) if there is none. (Lesson 043)
fn right_triangle(total: u32) -> (u32, u32, u32) {
    let mut found = (0, 0, 0);
    todo!();
    found
}

// 30. Count the rows from 1 to n in which no column from 1 to n makes row *
// column equal to target. Use `continue` with a label to skip to the next row.
// (Lesson 043)
fn rows_without(n: u32, target: u32) -> u32 {
    let mut count = 0;
    todo!();
    count
}

// 31. Write the body of a function that never returns. It should panic with
// the message "fatal: " followed by the reason. (Lesson 044)
fn fatal(reason: &str) -> ! {
    todo!()
}

// 32. How many steps does the Collatz sequence take to reach 1? Halve even
// numbers, and turn odd ones into 3n + 1. (Lesson 038)
fn collatz_steps(start: u64) -> u32 {
    todo!()
}

// 33. Answer with the nth Fibonacci number: 0, 1, 1, 2, 3, 5, 8 ... where the
// 0th is 0. (Lesson 039)
fn fibonacci(n: u32) -> u64 {
    todo!()
}

// 34. Reverse the digits of a number, so that 123 becomes 321. (Lesson 038)
fn reverse_digits(number: u32) -> u32 {
    todo!()
}

// 35. Find the largest prime that is not above n (n is at least 2). Combine a
// loop with `is_prime`. (Lesson 040)
fn largest_prime_up_to(n: u32) -> u32 {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_lucky() {
    assert_eq!(call_lucky(), 7);
}

#[test]
fn c02_perimeter() {
    assert_eq!(perimeter(3, 4), 14);
}

#[test]
fn c03_square_perimeter() {
    assert_eq!(square_perimeter(5), 20);
}

#[test]
fn c04_cube() {
    assert_eq!(cube(3), 27);
    assert_eq!(cube(-2), -8);
}

#[test]
fn c05_sum_and_product() {
    assert_eq!(sum_and_product(3, 4), (7, 12));
}

#[test]
fn c06_divide_or_zero() {
    assert_eq!(divide_or_zero(8, 2), 4);
    assert_eq!(divide_or_zero(8, 0), 0);
}

#[test]
fn c07_block_area() {
    assert_eq!(block_area(), 24);
}

#[test]
fn c08_larger() {
    assert_eq!(larger(3, 9), 9);
    assert_eq!(larger(9, 3), 9);
    assert_eq!(larger(4, 4), 4);
}

#[test]
fn c09_parity() {
    assert_eq!(parity(4), "even");
    assert_eq!(parity(-3), "odd");
}

#[test]
fn c10_feels() {
    assert_eq!(feels(9), "cold");
    assert_eq!(feels(10), "mild");
    assert_eq!(feels(25), "mild");
    assert_eq!(feels(26), "hot");
}

#[test]
fn c11_keep_between() {
    assert_eq!(keep_between(5, 1, 10), 5);
    assert_eq!(keep_between(-5, 1, 10), 1);
    assert_eq!(keep_between(50, 1, 10), 10);
}

#[test]
fn c12_is_leap() {
    assert!(is_leap(2024));
    assert!(!is_leap(2023));
    assert!(!is_leap(1900));
    assert!(is_leap(2000));
}

#[test]
fn c13_double_past_100() {
    assert_eq!(double_past_100(1), 128);
    assert_eq!(double_past_100(60), 120);
    assert_eq!(double_past_100(50), 200);
}

#[test]
fn c14_next_multiple_of_7() {
    assert_eq!(next_multiple_of_7(0), 7);
    assert_eq!(next_multiple_of_7(20), 21);
    assert_eq!(next_multiple_of_7(21), 28);
}

#[test]
fn c15_count_digits() {
    assert_eq!(count_digits(7), 1);
    assert_eq!(count_digits(12345), 5);
}

#[test]
fn c16_digit_sum() {
    assert_eq!(digit_sum(123), 6);
    assert_eq!(digit_sum(9009), 18);
    assert_eq!(digit_sum(0), 0);
}

#[test]
fn c17_gcd() {
    assert_eq!(gcd(12, 18), 6);
    assert_eq!(gcd(7, 5), 1);
    assert_eq!(gcd(9, 0), 9);
}

#[test]
fn c18_years_to_double() {
    assert_eq!(years_to_double(), 8);
}

#[test]
fn c19_sum_below() {
    assert_eq!(sum_below(5), 10);
    assert_eq!(sum_below(0), 0);
    assert_eq!(sum_below(101), 5050);
}

#[test]
fn c20_power() {
    assert_eq!(power(2, 10), 1024);
    assert_eq!(power(7, 0), 1);
    assert_eq!(power(-3, 3), -27);
}

#[test]
fn c21_factorial() {
    assert_eq!(factorial(5), 120);
    assert_eq!(factorial(0), 1);
    assert_eq!(factorial(20), 2432902008176640000);
}

#[test]
fn c22_sum_of_squares() {
    assert_eq!(sum_of_squares(3), 14);
    assert_eq!(sum_of_squares(10), 385);
}

#[test]
fn c23_count_divisors() {
    assert_eq!(count_divisors(12), 6);
    assert_eq!(count_divisors(13), 2);
    assert_eq!(count_divisors(1), 1);
}

#[test]
fn c24_is_prime() {
    assert!(is_prime(2));
    assert!(is_prime(97));
    assert!(!is_prime(1));
    assert!(!is_prime(91));
}

#[test]
fn c25_countdown() {
    assert_eq!(countdown(3), "3 2 1 go");
    assert_eq!(countdown(0), "go");
}

#[test]
fn c26_sum_of_fives() {
    assert_eq!(sum_of_fives(20), 30);
    assert_eq!(sum_of_fives(21), 50);
}

#[test]
fn c27_sum_without_threes() {
    assert_eq!(sum_without_threes(6), 12);
    assert_eq!(sum_without_threes(10), 37);
}

#[test]
fn c28_fizz_buzz() {
    assert_eq!(fizz_buzz(7), "7");
    assert_eq!(fizz_buzz(9), "Fizz");
    assert_eq!(fizz_buzz(20), "Buzz");
    assert_eq!(fizz_buzz(30), "FizzBuzz");
}

#[test]
fn c29_right_triangle() {
    assert_eq!(right_triangle(12), (3, 4, 5));
    assert_eq!(right_triangle(30), (5, 12, 13));
    assert_eq!(right_triangle(13), (0, 0, 0));
}

#[test]
fn c30_rows_without() {
    assert_eq!(rows_without(5, 4), 2);
    assert_eq!(rows_without(5, 7), 5);
}

#[test]
fn c31_fatal() {
    let result = std::panic::catch_unwind(|| fatal("no disk"));
    let message = result.unwrap_err().downcast::<String>();
    assert_eq!(*message.expect("panic with a formatted message"), "fatal: no disk");
}

#[test]
fn c32_collatz_steps() {
    assert_eq!(collatz_steps(1), 0);
    assert_eq!(collatz_steps(6), 8);
    assert_eq!(collatz_steps(27), 111);
}

#[test]
fn c33_fibonacci() {
    assert_eq!(fibonacci(0), 0);
    assert_eq!(fibonacci(1), 1);
    assert_eq!(fibonacci(10), 55);
    assert_eq!(fibonacci(90), 2880067194370816120);
}

#[test]
fn c34_reverse_digits() {
    assert_eq!(reverse_digits(123), 321);
    assert_eq!(reverse_digits(1200), 21);
}

#[test]
fn c35_largest_prime_up_to() {
    assert_eq!(largest_prime_up_to(2), 2);
    assert_eq!(largest_prime_up_to(10), 7);
    assert_eq!(largest_prime_up_to(100), 97);
}
