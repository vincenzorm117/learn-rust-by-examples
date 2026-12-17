// Worked answers for quiz 4: Functions and control flow
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Write a whole function called `lucky` that takes nothing and answers with
// 7. The function below should call it. (Lesson 030)
fn lucky() -> i32 {
    7
}

fn call_lucky() -> i32 {
    lucky()
}

// 2. Answer with the perimeter of a rectangle. (Lesson 031)
fn perimeter(width: i32, height: i32) -> i32 {
    2 * (width + height)
}

// 3. Call `perimeter` from the challenge above to get the perimeter of a
// square. (Lesson 031)
fn square_perimeter(side: i32) -> i32 {
    perimeter(side, side)
}

// 4. Cube the number. (Lesson 032)
fn cube(n: i32) -> i32 {
    n * n * n
}

// 5. Answer with the sum and the product, as a tuple. (Lesson 032)
fn sum_and_product(a: i32, b: i32) -> (i32, i32) {
    (a + b, a * b)
}

// 6. Use `return` to leave early with 0 if b is 0. Otherwise answer with a /
// b. (Lesson 032)
fn divide_or_zero(a: i32, b: i32) -> i32 {
    if b == 0 {
        return 0;
    }
    a / b
}

// 7. Give `area` the value of a block that creates a width of 4 and a height
// of 6, then multiplies them. (Lesson 033)
fn block_area() -> i32 {
    let area = {
        let width = 4;
        let height = 6;
        width * height
    };
    area
}

// 8. Answer with the larger number, using if and not a method. (Lesson 035)
fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

// 9. Answer with "even" or "odd". (Lesson 035)
fn parity(n: i32) -> &'static str {
    if n % 2 == 0 { "even" } else { "odd" }
}

// 10. Answer with "cold" below 10 degrees, "hot" above 25, and "mild"
// otherwise. (Lesson 034)
fn feels(degrees: i32) -> &'static str {
    if degrees < 10 {
        "cold"
    } else if degrees > 25 {
        "hot"
    } else {
        "mild"
    }
}

// 11. Keep the number between low and high: answer with low if it is too small
// and high if it is too large. (Lesson 035)
fn keep_between(n: i32, low: i32, high: i32) -> i32 {
    if n < low {
        low
    } else if n > high {
        high
    } else {
        n
    }
}

// 12. A year is a leap year if it divides by 4, except for centuries, which
// must divide by 400. (Lesson 034)
fn is_leap(year: u32) -> bool {
    if year % 100 == 0 { year % 400 == 0 } else { year % 4 == 0 }
}

// 13. Use `loop` to double n until it is over 100, then answer with it. Always
// double at least once. (Lesson 036)
fn double_past_100(start: i32) -> i32 {
    let mut n = start;
    loop {
        n *= 2;
        if n > 100 {
            break;
        }
    }
    n
}

// 14. Find the first multiple of 7 that is greater than n (which is not
// negative). Let `break` carry the answer out of the loop. (Lesson 037)
fn next_multiple_of_7(n: i32) -> i32 {
    let mut candidate = 0;
    loop {
        candidate += 7;
        if candidate > n {
            break candidate;
        }
    }
}

// 15. Count the digits of a positive number, by dividing by 10 in a while
// loop. (Lesson 038)
fn count_digits(number: u32) -> u32 {
    let mut n = number;
    let mut digits = 0;
    while n > 0 {
        n /= 10;
        digits += 1;
    }
    digits
}

// 16. Add up the digits of the number. (Lesson 038)
fn digit_sum(number: u32) -> u32 {
    let mut n = number;
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

// 17. Find the greatest common divisor: while b is not 0, replace (a, b) with
// (b, a % b). Then a is the answer. (Lesson 038)
fn gcd(first: u32, second: u32) -> u32 {
    let (mut a, mut b) = (first, second);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

// 18. How many years until savings at least double, if they grow by 10% at the
// end of every year? Start from 100.0. (Lesson 038)
fn years_to_double() -> u32 {
    let mut savings = 100.0;
    let mut years = 0;
    while savings < 200.0 {
        savings *= 1.1;
        years += 1;
    }
    years
}

// 19. Add up the numbers from 0 up to but not including n. (Lesson 039)
fn sum_below(n: u32) -> u32 {
    let mut total = 0;
    for i in 0..n {
        total += i;
    }
    total
}

// 20. Raise base to a power by multiplying in a loop, without using pow.
// (Lesson 039)
fn power(base: i32, exponent: u32) -> i32 {
    let mut result = 1;
    for _ in 0..exponent {
        result *= base;
    }
    result
}

// 21. Multiply all numbers from 1 to n, including n. (Lesson 040)
fn factorial(n: u64) -> u64 {
    let mut result = 1;
    for i in 1..=n {
        result *= i;
    }
    result
}

// 22. Add up the squares of 1 to n, including n. (Lesson 040)
fn sum_of_squares(n: u32) -> u32 {
    let mut sum = 0;
    for i in 1..=n {
        sum += i * i;
    }
    sum
}

// 23. How many numbers from 1 to n divide n without a remainder? (Lesson 040)
fn count_divisors(n: u32) -> u32 {
    let mut count = 0;
    for i in 1..=n {
        if n % i == 0 {
            count += 1;
        }
    }
    count
}

// 24. A prime is greater than 1 and divides only by 1 and itself. You may call
// `count_divisors`. (Lesson 040)
fn is_prime(n: u32) -> bool {
    count_divisors(n) == 2
}

// 25. Produce a countdown like "3 2 1 go" in the String. s.push_str(...) adds
// text to the end of a String. (Lesson 041)
fn countdown(from: u32) -> String {
    let mut s = String::new();
    for i in (1..=from).rev() {
        s.push_str(&format!("{i} "));
    }
    s.push_str("go");
    s
}

// 26. Add up every fifth number, starting from 0 and staying below n: 0, 5, 10
// and so on. Use step_by. (Lesson 041)
fn sum_of_fives(n: usize) -> usize {
    let mut sum = 0;
    for i in (0..n).step_by(5) {
        sum += i;
    }
    sum
}

// 27. Add up 1 to n, but use `continue` to skip the multiples of 3. (Lesson
// 042)
fn sum_without_threes(n: u32) -> u32 {
    let mut sum = 0;
    for i in 1..=n {
        if i % 3 == 0 {
            continue;
        }
        sum += i;
    }
    sum
}

// 28. FizzBuzz for one number: "Fizz" for multiples of 3, "Buzz" for multiples
// of 5, "FizzBuzz" for both, and otherwise the number itself as text. (Lesson
// 042)
fn fizz_buzz(n: u32) -> String {
    if n % 15 == 0 {
        format!("FizzBuzz")
    } else if n % 3 == 0 {
        format!("Fizz")
    } else if n % 5 == 0 {
        format!("Buzz")
    } else {
        format!("{n}")
    }
}

// 29. Find a, b and c, all from 1 to 20 with a < b < c, where a*a + b*b == c*c
// and a + b + c == total. Leave all the loops with one labelled break. Answer
// (0, 0, 0) if there is none. (Lesson 043)
fn right_triangle(total: u32) -> (u32, u32, u32) {
    let mut found = (0, 0, 0);
    'search: for a in 1..=20 {
        for b in a + 1..=20 {
            for c in b + 1..=20 {
                if a * a + b * b == c * c && a + b + c == total {
                    found = (a, b, c);
                    break 'search;
                }
            }
        }
    }
    found
}

// 30. Count the rows from 1 to n in which no column from 1 to n makes row *
// column equal to target. Use `continue` with a label to skip to the next row.
// (Lesson 043)
fn rows_without(n: u32, target: u32) -> u32 {
    let mut count = 0;
    'rows: for row in 1..=n {
        for column in 1..=n {
            if row * column == target {
                continue 'rows;
            }
        }
        count += 1;
    }
    count
}

// 31. Write the body of a function that never returns. It should panic with
// the message "fatal: " followed by the reason. (Lesson 044)
fn fatal(reason: &str) -> ! {
    panic!("fatal: {reason}")
}

// 32. How many steps does the Collatz sequence take to reach 1? Halve even
// numbers, and turn odd ones into 3n + 1. (Lesson 038)
fn collatz_steps(start: u64) -> u32 {
    let mut n = start;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    steps
}

// 33. Answer with the nth Fibonacci number: 0, 1, 1, 2, 3, 5, 8 ... where the
// 0th is 0. (Lesson 039)
fn fibonacci(n: u32) -> u64 {
    let (mut a, mut b) = (0, 1);
    for _ in 0..n {
        (a, b) = (b, a + b);
    }
    a
}

// 34. Reverse the digits of a number, so that 123 becomes 321. (Lesson 038)
fn reverse_digits(number: u32) -> u32 {
    let mut n = number;
    let mut reversed = 0;
    while n > 0 {
        reversed = reversed * 10 + n % 10;
        n /= 10;
    }
    reversed
}

// 35. Find the largest prime that is not above n (n is at least 2). Combine a
// loop with `is_prime`. (Lesson 040)
fn largest_prime_up_to(n: u32) -> u32 {
    for candidate in (2..=n).rev() {
        if is_prime(candidate) {
            return candidate;
        }
    }
    2
}
