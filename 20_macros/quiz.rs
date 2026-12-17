// Quiz 20: Macros (lessons 198-202)
//
// Replace each todo!() with your own code, then run: ./quiz 20
// Check just one challenge, such as number 3: ./quiz 20 3
// Worked answers: quiz_answers.rs, next to this file
//
// Until you solve them, these macros accept anything at all and stop with
// todo!(). Replace the whole pattern as well as the body.

#![allow(unused)]

// 1. Write a macro without arguments that becomes the number 42. (Lesson 198)
macro_rules! answer {
    ($($anything:tt)*) => {
        todo!()
    };
}

// 2. Write a macro that squares an expression. square!(1 + 2) must give 9, and
// the expression must be evaluated only once. (Lesson 199)
macro_rules! square {
    ($($anything:tt)*) => {
        todo!()
    };
}

// 3. Write a macro that gives the expression and its value as text:
// describe!(2 * 3) becomes "2 * 3 = 6". Use {:?} for the value. (Lesson 199)
macro_rules! describe {
    ($($anything:tt)*) => {
        todo!()
    };
}

// 4. Write a macro that defines a function with the given name, which answers
// with the given i32. Only the body is missing. (Lesson 198)
macro_rules! constant_fn {
    ($name:ident, $value:expr) => {
        fn $name() -> i32 {
            todo!()
        }
    };
}

constant_fn!(seven, 7);
constant_fn!(dozen, 6 * 2);

// 5. Write a macro that adds up any number of expressions. sum!() gives 0.
// (Lesson 200)
macro_rules! sum {
    ($($anything:tt)*) => {
        todo!()
    };
}

// 6. Write a macro like vec!, which turns every item into a String with
// to_string. Allow a comma after the last item. (Lesson 200)
macro_rules! strings {
    ($($anything:tt)*) => {
        todo!()
    };
}

// 7. Write a macro with three patterns: convert!(5 km to m) gives 5000,
// convert!(3 h to min) gives 180, and convert!(2 m to cm) gives 200. Hint: an
// expr cannot be followed by a word, but a `literal` can. (Lesson 201)
macro_rules! convert {
    ($($anything:tt)*) => {
        todo!()
    };
}

// 8. Write a recursive macro that gives the smallest of one or more
// expressions. Evaluate each expression only once. (Lesson 202)
macro_rules! smallest {
    ($($anything:tt)*) => {
        todo!()
    };
}

// 9. Write a macro for maps: hash_map! { "a" => 1, "b" => 2 }. A comma after
// the last pair is allowed, and an empty map as well. (Lesson 200)
use std::collections::HashMap;

macro_rules! hash_map {
    ($($anything:tt)*) => {
        todo!()
    };
}

// 10. Write a macro that defines a simple enum together with a method `name`,
// which gives the variant's name as text. Only the method's body is missing.
// Hint: repeat a match arm for each variant. (Lesson 201)
macro_rules! named_enum {
    ($name:ident { $( $variant:ident ),* $(,)? }) => {
        #[derive(Clone, Copy)]
        enum $name {
            $( $variant ),*
        }

        impl $name {
            fn name(self) -> &'static str {
                todo!()
            }
        }
    };
}

named_enum!(Fruit { Apple, Pear, Plum });

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_answer() {
    let n: i32 = answer!();
    assert_eq!(n, 42);
}

#[test]
fn c02_square() {
    let n: i32 = square!(1 + 2);
    assert_eq!(n, 9);
    let mut calls = 0;
    let mut next = || {
        calls += 1;
        calls + 4
    };
    let n: i32 = square!(next());
    assert_eq!(n, 25);
    assert_eq!(calls, 1);
}

#[test]
fn c03_describe() {
    let text: String = describe!(2 * 3);
    assert_eq!(text, "2 * 3 = 6");
    let text: String = describe!("a".len());
    assert_eq!(text, "\"a\".len() = 1");
}

#[test]
fn c04_constant_fn() {
    assert_eq!((seven(), dozen()), (7, 12));
}

#[test]
fn c05_sum() {
    let n: i32 = sum!(1, 2 * 5, 3);
    assert_eq!(n, 14);
    let n: i32 = sum!();
    assert_eq!(n, 0);
}

#[test]
fn c06_strings() {
    let list: Vec<String> = strings!["a", 5, 'c',];
    assert_eq!(list, ["a", "5", "c"]);
    let list: Vec<String> = strings![];
    assert!(list.is_empty());
}

#[test]
fn c07_convert() {
    let (a, b, c): (i32, i32, i32) = (convert!(5 km to m), convert!(3 h to min), convert!(2 m to cm));
    assert_eq!((a, b, c), (5000, 180, 200));
}

#[test]
fn c08_smallest() {
    let n: i32 = smallest!(4);
    assert_eq!(n, 4);
    let n: i32 = smallest!(4, 1 + 1, 9);
    assert_eq!(n, 2);
}

#[test]
fn c09_hash_map() {
    let map: HashMap<&str, i32> = hash_map! { "a" => 1, "b" => 2, };
    assert_eq!(map, HashMap::from([("a", 1), ("b", 2)]));
    let empty: HashMap<&str, i32> = hash_map! {};
    assert!(empty.is_empty());
}

#[test]
fn c10_named_enum() {
    assert_eq!(Fruit::Apple.name(), "Apple");
    assert_eq!(Fruit::Plum.name(), "Plum");
}
