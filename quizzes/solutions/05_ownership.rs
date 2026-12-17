// Worked answers for quiz 5: Ownership and borrowing
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Create a String holding "owned". (Lesson 046)
fn make_owned() -> String {
    String::from("owned")
}

// 2. Create a String that can hold at least 50 bytes without growing, and is
// still empty. (Lesson 046)
fn roomy() -> String {
    String::with_capacity(50)
}

// 3. Move `a` into a new variable `b`, and answer with `b`. (Lesson 047)
fn move_it(a: String) -> String {
    let b = a;
    b
}

// 4. Answer with two independent copies of the text. (Lesson 048)
fn two_copies(text: String) -> (String, String) {
    (text.clone(), text)
}

// 5. Answer with the original text, and a copy that has "!" added to the end.
// (Lesson 048)
fn original_and_loud(text: String) -> (String, String) {
    let mut loud = text.clone();
    loud.push('!');
    (text, loud)
}

// 6. Answer with the same point twice. Is a clone needed here? (Lesson 049)
fn same_point_twice(point: (i32, i32)) -> ((i32, i32), (i32, i32)) {
    (point, point)
}

// 7. Take ownership of the text, add "!" to it and hand it back. Add `mut`
// where it is needed. (Lesson 050)
fn exclaim(mut text: String) -> String {
    text.push('!');
    text
}

// 8. `exclaim` consumes its argument. Call it, but still answer with both the
// original and the changed text. (Lesson 050)
fn keep_both(text: String) -> (String, String) {
    let changed = exclaim(text.clone());
    (text, changed)
}

// 9. Answer with the length of the text you are lent. (Lesson 051)
fn length(text: &String) -> usize {
    text.len()
}

// 10. Call `length` on the text, then answer with the text itself and its
// length. (Lesson 051)
fn with_length(text: String) -> (String, usize) {
    let n = length(&text);
    (text, n)
}

// 11. Are the two texts equally long? (Lesson 051)
fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

// 12. You may only read the text. Answer with a new String that has "?" added.
// (Lesson 052)
fn as_question(text: &String) -> String {
    let mut question = text.clone();
    question.push('?');
    question
}

// 13. Add "!" to the end of the text you are lent. (Lesson 053)
fn shout(text: &mut String) {
    text.push('!');
}

// 14. Create a String "go", call `shout` on it three times, and answer with
// it. (Lesson 053)
fn shout_three_times() -> String {
    let mut s = String::from("go");
    for _ in 0..3 {
        shout(&mut s);
    }
    s
}

// 15. Replace the contents of the text with "(empty)" if it has no characters.
// Otherwise leave it alone. (Lesson 053)
fn mark_empty(text: &mut String) {
    if text.is_empty() {
        text.push_str("(empty)");
    }
}

// 16. Add 1 to the number you are lent. (Lesson 054)
fn add_one(n: &mut i32) {
    *n += 1;
}

// 17. Set the number to zero, and answer with the value it had before. (Lesson
// 054)
fn reset(n: &mut i32) -> i32 {
    let old = *n;
    *n = 0;
    old
}

// 18. Add the two numbers behind the references. (Lesson 054)
fn add_refs(a: &i32, b: &i32) -> i32 {
    *a + *b
}

// 19. Is the number behind the reference positive? (Lesson 054)
fn is_positive(n: &i32) -> bool {
    *n > 0
}

// 20. Swap the two numbers, without std::mem::swap. (Lesson 054)
fn swap_numbers(a: &mut i32, b: &mut i32) {
    let old_a = *a;
    *a = *b;
    *b = old_a;
}

// 21. Two changes to one variable: use `add_one` twice on `n`, then answer
// with it. (Lesson 055)
fn add_two(start: i32) -> i32 {
    let mut n = start;
    add_one(&mut n);
    add_one(&mut n);
    n
}

// 22. Read the length first, then add it to the text as digits, so "abc"
// becomes "abc3". s.push_str(&format!(...)) adds formatted text. (Lesson 056)
fn append_length(text: &mut String) {
    let length = text.len();
    text.push_str(&format!("{length}"));
}

// 23. Create the greeting "Hello, NAME" here and hand it over to the caller. A
// reference to it could not outlive this function. (Lesson 058)
fn make_greeting(name: &String) -> String {
    format!("Hello, {name}")
}

// 24. Take the text out, leaving an empty String behind. (Lesson 059)
fn take_text(slot: &mut String) -> String {
    std::mem::take(slot)
}

// 25. Put the new text in place, and answer with the old text. Do not clone
// anything. (Lesson 059)
fn exchange(slot: &mut String, new: String) -> String {
    std::mem::replace(slot, new)
}

// 26. Swap the contents of the two texts. std::mem has a function for this.
// (Lesson 059)
fn swap_texts(a: &mut String, b: &mut String) {
    std::mem::swap(a, b);
}

// 27. Move all text from `from` to the end of `to`, so that `from` ends up
// empty. (Lesson 053)
fn pour(from: &mut String, to: &mut String) {
    to.push_str(from);
    from.clear();
}

// 28. `best` holds the highest score so far. If `score` beats it, update it
// and answer true. Otherwise answer false. (Lesson 054)
fn update_best(best: &mut u32, score: u32) -> bool {
    if score > *best {
        *best = score;
        true
    } else {
        false
    }
}
