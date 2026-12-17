// Worked answers for quiz 6: Arrays, slices and strings
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Create an array of the first four even numbers, starting from 2. (Lesson
// 060)
fn first_evens() -> [i32; 4] {
    [2, 4, 6, 8]
}

// 2. Create an array of one hundred zeros. (Lesson 060)
fn hundred_zeros() -> [u8; 100] {
    [0; 100]
}

// 3. Swap the first and the last element. (Lesson 060)
fn swap_ends(mut numbers: [i32; 4]) -> [i32; 4] {
    let first = numbers[0];
    numbers[0] = numbers[3];
    numbers[3] = first;
    numbers
}

// 4. Answer with the number at this row and column of the grid. (Lesson 060)
fn cell(grid: [[i32; 3]; 2], row: usize, column: usize) -> i32 {
    grid[row][column]
}

// 5. Answer with the last element. It must work for any slice that is not
// empty. (Lesson 061)
fn last(numbers: &[i32]) -> i32 {
    numbers[numbers.len() - 1]
}

// 6. Add up all the numbers with a loop. (Lesson 062)
fn sum(numbers: &[i32]) -> i32 {
    let mut total = 0;
    for n in numbers {
        total += n;
    }
    total
}

// 7. Find the largest number. The slice is never empty, but all numbers may be
// negative. (Lesson 062)
fn largest(numbers: &[i32]) -> i32 {
    let mut best = numbers[0];
    for &n in numbers {
        if n > best {
            best = n;
        }
    }
    best
}

// 8. How many of the numbers are even? (Lesson 062)
fn count_even(numbers: &[i32]) -> usize {
    let mut count = 0;
    for n in numbers {
        if n % 2 == 0 {
            count += 1;
        }
    }
    count
}

// 9. Answer with the position of the first zero, or with the length if there
// is none. Use enumerate. (Lesson 062)
fn position_of_zero(numbers: &[i32]) -> usize {
    for (i, n) in numbers.iter().enumerate() {
        if *n == 0 {
            return i;
        }
    }
    numbers.len()
}

// 10. Answer with everything except the first and the last element. There are
// always at least two. (Lesson 063)
fn inner_part(numbers: &[i32]) -> &[i32] {
    &numbers[1..numbers.len() - 1]
}

// 11. Answer with the first n elements, or with all of them if there are fewer
// than n. (Lesson 063)
fn first_n(numbers: &[i32], n: usize) -> &[i32] {
    &numbers[..n.min(numbers.len())]
}

// 12. Answer with the element at the index, or None if there is none. `get`
// gives you a reference; add .copied() to turn it into a number. (Lesson 061)
fn safe_get(numbers: &[i32], index: usize) -> Option<i32> {
    numbers.get(index).copied()
}

// 13. Double every number in place. (Lesson 064)
fn double_all(numbers: &mut [i32]) {
    for n in numbers {
        *n *= 2;
    }
}

// 14. Sort only the second half of the slice. Its length is always even.
// (Lesson 064)
fn sort_second_half(numbers: &mut [i32]) {
    let middle = numbers.len() / 2;
    numbers[middle..].sort();
}

// 15. Reverse the slice in place, without the reverse method. swap(i, j)
// exchanges two elements. (Lesson 064)
fn reverse_in_place(numbers: &mut [i32]) {
    let length = numbers.len();
    for i in 0..length / 2 {
        numbers.swap(i, length - 1 - i);
    }
}

// 16. Turn the borrowed text into an owned String. (Lesson 065)
fn to_owned_text(text: &str) -> String {
    text.to_string()
}

// 17. Answer with the first three bytes of the text as a view, without
// copying. The text is ASCII and long enough. (Lesson 065)
fn first_three(text: &str) -> &str {
    &text[..3]
}

// 18. Is the text longer than 5 bytes? Because the parameter is a &str, the
// tests can pass both literals and Strings. (Lesson 066)
fn is_long(text: &str) -> bool {
    text.len() > 5
}

// 19. Join the words with a space between them, using format!. (Lesson 067)
fn full_name(first: &str, last: &str) -> String {
    format!("{first} {last}")
}

// 20. Build a String from the characters a to e by pushing them in a loop.
// (Lesson 067)
fn a_to_e() -> String {
    let mut s = String::new();
    for c in 'a'..='e' {
        s.push(c);
    }
    s
}

// 21. Produce a line of the given width from the character '='. (Lesson 067)
fn line(width: usize) -> String {
    "=".repeat(width)
}

// 22. Join the parts with " > " between them. (Lesson 067)
fn path(parts: &[&str]) -> String {
    parts.join(" > ")
}

// 23. How many characters (not bytes) does the text have? (Lesson 068)
fn character_count(text: &str) -> usize {
    text.chars().count()
}

// 24. Does the text consist only of ASCII characters? Compare two counts, or
// find the method that answers this. (Lesson 068)
fn only_ascii(text: &str) -> bool {
    text.is_ascii()
}

// 25. Answer with the first character, or None for empty text. (Lesson 069)
fn first_char(text: &str) -> Option<char> {
    text.chars().next()
}

// 26. Count how often the letter appears in the text. (Lesson 069)
fn count_letter(text: &str, letter: char) -> usize {
    let mut count = 0;
    for c in text.chars() {
        if c == letter {
            count += 1;
        }
    }
    count
}

// 27. Build the text backwards. It may contain characters of any size. (Lesson
// 069)
fn backwards(text: &str) -> String {
    let mut result = String::new();
    for c in text.chars().rev() {
        result.push(c);
    }
    result
}

// 28. Does the file name end in ".rs"? (Lesson 070)
fn is_rust_file(name: &str) -> bool {
    name.ends_with(".rs")
}

// 29. Trim the text and turn it into lower case. (Lesson 070)
fn tidy(text: &str) -> String {
    text.trim().to_lowercase()
}

// 30. Count the words. They may be separated by several spaces. (Lesson 070)
fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

// 31. Find the longest word. If several are equally long, answer with the
// first. Answer "" if there are none. (Lesson 070)
fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

// 32. Parse the text as an i32, after removing the spaces around it. Answer
// with 0 if that fails: .unwrap_or(0) does this. (Lesson 071)
fn number_or_zero(text: &str) -> i32 {
    text.trim().parse().unwrap_or(0)
}

// 33. Write the Windows path C:\temp\new as a raw string. (Lesson 072)
fn windows_path() -> &'static str {
    r"C:\temp\new"
}

// 34. Does the text read the same in both directions? Ignore upper and lower
// case, and anything that is not a letter. (Lesson 069)
fn is_palindrome(text: &str) -> bool {
    let mut letters = String::new();
    for c in text.chars() {
        if c.is_alphabetic() {
            letters.push(c.to_ascii_lowercase());
        }
    }
    letters == backwards(&letters)
}

// 35. Shorten repeated letters: "aaabcc" becomes "a3b1c2". (Lesson 069)
fn compress(text: &str) -> String {
    let mut result = String::new();
    let mut previous = ' ';
    let mut count = 0;
    for c in text.chars() {
        if count > 0 && c != previous {
            result.push_str(&format!("{previous}{count}"));
            count = 0;
        }
        previous = c;
        count += 1;
    }
    if count > 0 {
        result.push_str(&format!("{previous}{count}"));
    }
    result
}
