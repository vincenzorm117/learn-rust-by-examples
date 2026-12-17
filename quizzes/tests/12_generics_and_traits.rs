// Quiz 12: Generics and traits (lessons 124-143)
//
// Replace each todo!() with your own code, then run: ./quiz 12
// Check just one challenge, such as number 3: ./quiz 12 3
// Worked answers: quizzes/solutions/12_generics_and_traits.rs

#![allow(unused)]

// 1. Swap the two values, whatever their types are. (Lesson 124)
fn swap<A, B>(pair: (A, B)) -> (B, A) {
    todo!()
}

// 2. Answer with the last item, or with the fallback if there is none. (Lesson
// 124)
fn last_or<T>(mut items: Vec<T>, fallback: T) -> T {
    todo!()
}

// 3. Complete the generic stack. (Lesson 125)
struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Self {
        todo!()
    }

    fn push(&mut self, item: T) {
        todo!()
    }

    fn pop(&mut self) -> Option<T> {
        todo!()
    }

    /// Look at the top item without removing it.
    fn peek(&self) -> Option<&T> {
        todo!()
    }
}

// 4. Implement the trait for both types. A cat says "meow", and a number says
// itself, like "7". (Lesson 126)
trait Speak {
    fn speak(&self) -> String;
}

struct Cat;

impl Speak for Cat {
    fn speak(&self) -> String {
        todo!()
    }
}

impl Speak for i32 {
    fn speak(&self) -> String {
        todo!()
    }
}

// 5. Find the smallest item. The slice is never empty. (Lesson 127)
fn smallest<T: PartialOrd + Copy>(items: &[T]) -> T {
    todo!()
}

// 6. Show the item between two stars, like "*5*". Add the bound that this
// needs. (Lesson 127)
use std::fmt::Display;

fn starred<T>(item: T) -> String {
    todo!()
}

// 7. How many items are equal to the wanted one? Write the bound in a where
// clause. (Lesson 128)
fn count_equal<T>(items: &[T], wanted: &T) -> usize
{
    todo!()
}

// 8. Write the default method `invoice`, giving text like "tea: 3 EUR". Then
// make Gift override it with "a gift". (Lesson 129)
trait Product {
    fn name(&self) -> String;
    fn price(&self) -> u32;

    fn invoice(&self) -> String {
        todo!()
    }
}

struct Tea;
struct Gift;

impl Product for Tea {
    fn name(&self) -> String {
        String::from("tea")
    }
    fn price(&self) -> u32 {
        3
    }
}

impl Product for Gift {
    fn name(&self) -> String {
        String::from("gift")
    }
    fn price(&self) -> u32 {
        0
    }
    // override `invoice` here
}

// 9. Add up the prices of two products, which may be of different types.
// (Lesson 130)
fn price_of_both(a: &impl Product, b: &impl Product) -> u32 {
    todo!()
}

// 10. Add up the prices of a mixed list of products. (Lesson 131)
fn total_price(products: &[Box<dyn Product>]) -> u32 {
    todo!()
}

// 11. Answer with a Tea for "tea", a Gift for "gift", and None for any other
// name. (Lesson 131)
fn find_product(name: &str) -> Option<Box<dyn Product>> {
    todo!()
}

// 12. Implement `Source` for Letters. Choose the right Item type: `take_next`
// removes and answers with the last character. (Lesson 132)
trait Source {
    type Item;
    fn take_next(&mut self) -> Option<Self::Item>;
}

struct Letters(String);

impl Source for Letters {
    type Item = ();

    fn take_next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}

// 13. Produce the price with the currency's symbol in front, like "$5".
// (Lesson 133)
trait Currency {
    const SYMBOL: &'static str;
}

struct Dollar;
struct Euro;

impl Currency for Dollar {
    const SYMBOL: &'static str = "$";
}

impl Currency for Euro {
    const SYMBOL: &'static str = "€";
}

fn show_price<C: Currency>(amount: u32) -> String {
    todo!()
}

// 14. Show a time as hours and minutes with two digits each, like "09:05".
// (Lesson 134)
use std::fmt;

#[derive(Debug, PartialEq, Clone, Copy)]
struct Time {
    hours: u32,
    minutes: u32,
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!()
    }
}

// 15. Make a Time from a number of minutes since midnight. (Lesson 135)
impl From<u32> for Time {
    fn from(total: u32) -> Self {
        todo!()
    }
}

// 16. Accept anything that can become a String, and answer with its length.
// (Lesson 135)
fn length_of(text: impl Into<String>) -> usize {
    todo!()
}

// 17. Accept only the numbers 1 to 12. The error is text like "no month 13".
// (Lesson 136)
#[derive(Debug, PartialEq)]
struct Month(u8);

impl TryFrom<u8> for Month {
    type Error = String;

    fn try_from(n: u8) -> Result<Self, Self::Error> {
        todo!()
    }
}

// 18. Convert to u8, using 255 for numbers that are too large and 0 for
// negative ones. Use try_from, not `as`. (Lesson 136)
fn squeeze(n: i32) -> u8 {
    todo!()
}

// 19. Write the default by hand: 80 columns, 24 rows, and the title
// "untitled". Then build a window that differs only in its title. (Lesson 137)
#[derive(Debug, PartialEq)]
struct Window {
    columns: u32,
    rows: u32,
    title: String,
}

impl Default for Window {
    fn default() -> Self {
        todo!()
    }
}

fn titled_window(title: &str) -> Window {
    todo!()
}

// 20. Make + work for two Times. Past midnight, the clock starts again at
// 00:00. (Lesson 138)
impl std::ops::Add for Time {
    type Output = Time;

    fn add(self, other: Time) -> Time {
        todo!()
    }
}

// 21. Order cards by rank, highest first, and then by name from A to Z.
// (Lesson 139)
#[derive(Debug, PartialEq, Eq)]
struct Card {
    name: String,
    rank: u32,
}

impl Ord for Card {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        todo!()
    }
}

impl PartialOrd for Card {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        todo!()
    }
}

// 22. Boxed requires Display. Use that to write the default method, giving
// "[text]". (Lesson 140)
trait Boxed: Display {
    fn boxed(&self) -> String {
        todo!()
    }
}

impl Boxed for i32 {}
impl Boxed for Time {}

// 23. Wrap a String so that its debug output never shows the text, only one *
// for each character. (Lesson 141)
struct Password(String);

impl fmt::Debug for Password {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!()
    }
}

// 24. Add two arrays of the same length, element by element. (Lesson 142)
fn add_arrays<const N: usize>(a: [i32; N], b: [i32; N]) -> [i32; N] {
    todo!()
}

// 25. Give every type that has Display a `shout` method, which answers in
// upper case with "!" at the end. Write the whole impl. (Lesson 143)
trait Shout {
    fn shout(&self) -> String;
}

// Replace these two with a single impl that covers every T with Display.
impl Shout for &str {
    fn shout(&self) -> String {
        todo!()
    }
}
impl Shout for f64 {
    fn shout(&self) -> String {
        todo!()
    }
}

// 26. A small plug-in system: run the text through every filter in order. Trim
// removes spaces at the ends, Replace swaps one piece of text for another, and
// Limit keeps at most that many characters. (Lesson 131)
trait Filter {
    fn apply(&self, text: &str) -> String;
}

struct Trim;
struct Replace {
    from: String,
    to: String,
}
struct Limit(usize);

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        todo!()
    }
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        todo!()
    }
}

impl Filter for Limit {
    fn apply(&self, text: &str) -> String {
        todo!()
    }
}

fn run_filters(filters: &[Box<dyn Filter>], text: &str) -> String {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_swap() {
    assert_eq!(swap((1, "a")), ("a", 1));
}

#[test]
fn c02_last_or() {
    assert_eq!(last_or(vec![1, 2], 0), 2);
    assert_eq!(last_or(vec![], "none"), "none");
}

#[test]
fn c03_stack() {
    let mut stack = Stack::new();
    stack.push('a');
    stack.push('b');
    assert_eq!(stack.peek(), Some(&'b'));
    assert_eq!(stack.pop(), Some('b'));
    assert_eq!(stack.pop(), Some('a'));
    assert_eq!(stack.pop(), None);
}

#[test]
fn c04_speak() {
    assert_eq!(Cat.speak(), "meow");
    assert_eq!(7.speak(), "7");
}

#[test]
fn c05_smallest() {
    assert_eq!(smallest(&[4, 2, 8]), 2);
    assert_eq!(smallest(&[2.5, 0.5]), 0.5);
    assert_eq!(smallest(&['q', 'c']), 'c');
}

#[test]
fn c06_starred() {
    assert_eq!(starred(5), "*5*");
    assert_eq!(starred("x"), "*x*");
}

#[test]
fn c07_count_equal() {
    assert_eq!(count_equal(&[1, 2, 1], &1), 2);
    assert_eq!(count_equal(&["a"], &"b"), 0);
}

#[test]
fn c08_default_method() {
    assert_eq!(Tea.invoice(), "tea: 3 EUR");
    assert_eq!(Gift.invoice(), "a gift");
}

#[test]
fn c09_price_of_both() {
    assert_eq!(price_of_both(&Tea, &Gift), 3);
}

#[test]
fn c10_total_price() {
    assert_eq!(total_price(&[Box::new(Tea), Box::new(Gift), Box::new(Tea)]), 6);
}

#[test]
fn c11_find_product() {
    assert_eq!(find_product("tea").unwrap().price(), 3);
    assert_eq!(find_product("gift").unwrap().name(), "gift");
    assert!(find_product("car").is_none());
}

#[test]
fn c12_associated_type() {
    let mut letters = Letters(String::from("ab"));
    assert_eq!(format!("{:?}", letters.take_next()), "Some('b')");
    assert_eq!(format!("{:?}", letters.take_next()), "Some('a')");
    assert_eq!(format!("{:?}", letters.take_next()), "None");
}

#[test]
fn c13_show_price() {
    assert_eq!(show_price::<Dollar>(5), "$5");
    assert_eq!(show_price::<Euro>(9), "€9");
}

#[test]
fn c14_display_time() {
    assert_eq!(Time { hours: 9, minutes: 5 }.to_string(), "09:05");
    assert_eq!(format!("{}", Time { hours: 23, minutes: 59 }), "23:59");
}

#[test]
fn c15_time_from_minutes() {
    assert_eq!(Time::from(125), Time { hours: 2, minutes: 5 });
    let time: Time = 60.into();
    assert_eq!(time, Time { hours: 1, minutes: 0 });
}

#[test]
fn c16_length_of() {
    assert_eq!(length_of("abc"), 3);
    assert_eq!(length_of(String::from("ab")), 2);
    assert_eq!(length_of('x'), 1);
}

#[test]
fn c17_month_try_from() {
    assert_eq!(Month::try_from(12), Ok(Month(12)));
    assert_eq!(Month::try_from(13), Err(String::from("no month 13")));
    assert_eq!(Month::try_from(0), Err(String::from("no month 0")));
}

#[test]
fn c18_squeeze() {
    assert_eq!(squeeze(7), 7);
    assert_eq!(squeeze(-7), 0);
    assert_eq!(squeeze(700), 255);
}

#[test]
fn c19_default_window() {
    assert_eq!(Window::default().title, "untitled");
    assert_eq!(titled_window("main"), Window { columns: 80, rows: 24, title: String::from("main") });
}

#[test]
fn c20_add_times() {
    let late = Time { hours: 23, minutes: 50 };
    let short = Time { hours: 0, minutes: 25 };
    assert_eq!(late + short, Time { hours: 0, minutes: 15 });
    assert_eq!(short + short, Time { hours: 0, minutes: 50 });
}

#[test]
fn c21_card_order() {
    let card = |name: &str, rank| Card { name: name.to_string(), rank };
    let mut cards = vec![card("b", 1), card("c", 9), card("a", 1)];
    cards.sort();
    assert_eq!(cards, vec![card("c", 9), card("a", 1), card("b", 1)]);
    assert!(card("z", 5) < card("a", 4));
}

#[test]
fn c22_supertrait() {
    assert_eq!(5.boxed(), "[5]");
    assert_eq!(Time { hours: 1, minutes: 2 }.boxed(), "[01:02]");
}

#[test]
fn c23_password_debug() {
    assert_eq!(format!("{:?}", Password(String::from("hunter2"))), "*******");
}

#[test]
fn c24_add_arrays() {
    assert_eq!(add_arrays([1, 2, 3], [10, 20, 30]), [11, 22, 33]);
    assert_eq!(add_arrays([1], [1]), [2]);
}

#[test]
fn c25_shout_everything() {
    assert_eq!("hey".shout(), "HEY!");
    assert_eq!(1.5.shout(), "1.5!");
}

#[test]
fn c26_text_filters() {
    let replace = Replace { from: String::from("cat"), to: String::from("dog") };
    let filters: Vec<Box<dyn Filter>> = vec![Box::new(Trim), Box::new(replace), Box::new(Limit(7))];
    assert_eq!(run_filters(&filters, "  my cat sleeps "), "my dog ");
    assert_eq!(run_filters(&[], " x "), " x ");
}
