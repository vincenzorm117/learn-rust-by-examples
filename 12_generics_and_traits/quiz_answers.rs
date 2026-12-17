// Worked answers for quiz 12: Generics and traits
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Swap the two values, whatever their types are. (Lesson 124)
fn swap<A, B>(pair: (A, B)) -> (B, A) {
    (pair.1, pair.0)
}

// 2. Answer with the last item, or with the fallback if there is none. (Lesson
// 124)
fn last_or<T>(mut items: Vec<T>, fallback: T) -> T {
    match items.pop() {
        Some(item) => item,
        None => fallback,
    }
}

// 3. Complete the generic stack. (Lesson 125)
struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Self {
        Stack { items: Vec::new() }
    }

    fn push(&mut self, item: T) {
        self.items.push(item);
    }

    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    /// Look at the top item without removing it.
    fn peek(&self) -> Option<&T> {
        self.items.last()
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
        String::from("meow")
    }
}

impl Speak for i32 {
    fn speak(&self) -> String {
        format!("{self}")
    }
}

// 5. Find the smallest item. The slice is never empty. (Lesson 127)
fn smallest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut best = items[0];
    for &item in items {
        if item < best {
            best = item;
        }
    }
    best
}

// 6. Show the item between two stars, like "*5*". Add the bound that this
// needs. (Lesson 127)
use std::fmt::Display;

fn starred<T: Display>(item: T) -> String {
    format!("*{item}*")
}

// 7. How many items are equal to the wanted one? Write the bound in a where
// clause. (Lesson 128)
fn count_equal<T>(items: &[T], wanted: &T) -> usize
where
    T: PartialEq,
{
    let mut count = 0;
    for item in items {
        if item == wanted {
            count += 1;
        }
    }
    count
}

// 8. Write the default method `invoice`, giving text like "tea: 3 EUR". Then
// make Gift override it with "a gift". (Lesson 129)
trait Product {
    fn name(&self) -> String;
    fn price(&self) -> u32;

    fn invoice(&self) -> String {
        format!("{}: {} EUR", self.name(), self.price())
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
    fn invoice(&self) -> String {
        String::from("a gift")
    }
}

// 9. Add up the prices of two products, which may be of different types.
// (Lesson 130)
fn price_of_both(a: &impl Product, b: &impl Product) -> u32 {
    a.price() + b.price()
}

// 10. Add up the prices of a mixed list of products. (Lesson 131)
fn total_price(products: &[Box<dyn Product>]) -> u32 {
    let mut total = 0;
    for product in products {
        total += product.price();
    }
    total
}

// 11. Answer with a Tea for "tea", a Gift for "gift", and None for any other
// name. (Lesson 131)
fn find_product(name: &str) -> Option<Box<dyn Product>> {
    match name {
        "tea" => Some(Box::new(Tea)),
        "gift" => Some(Box::new(Gift)),
        _ => None,
    }
}

// 12. Implement `Source` for Letters. Choose the right Item type: `take_next`
// removes and answers with the last character. (Lesson 132)
trait Source {
    type Item;
    fn take_next(&mut self) -> Option<Self::Item>;
}

struct Letters(String);

impl Source for Letters {
    type Item = char;

    fn take_next(&mut self) -> Option<Self::Item> {
        self.0.pop()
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
    format!("{}{amount}", C::SYMBOL)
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
        write!(f, "{:02}:{:02}", self.hours, self.minutes)
    }
}

// 15. Make a Time from a number of minutes since midnight. (Lesson 135)
impl From<u32> for Time {
    fn from(total: u32) -> Self {
        Time { hours: total / 60, minutes: total % 60 }
    }
}

// 16. Accept anything that can become a String, and answer with its length.
// (Lesson 135)
fn length_of(text: impl Into<String>) -> usize {
    let text: String = text.into();
    text.len()
}

// 17. Accept only the numbers 1 to 12. The error is text like "no month 13".
// (Lesson 136)
#[derive(Debug, PartialEq)]
struct Month(u8);

impl TryFrom<u8> for Month {
    type Error = String;

    fn try_from(n: u8) -> Result<Self, Self::Error> {
        if (1..=12).contains(&n) { Ok(Month(n)) } else { Err(format!("no month {n}")) }
    }
}

// 18. Convert to u8, using 255 for numbers that are too large and 0 for
// negative ones. Use try_from, not `as`. (Lesson 136)
fn squeeze(n: i32) -> u8 {
    match u8::try_from(n) {
        Ok(small) => small,
        Err(_) if n < 0 => 0,
        Err(_) => 255,
    }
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
        Window { columns: 80, rows: 24, title: String::from("untitled") }
    }
}

fn titled_window(title: &str) -> Window {
    Window { title: title.to_string(), ..Default::default() }
}

// 20. Make + work for two Times. Past midnight, the clock starts again at
// 00:00. (Lesson 138)
impl std::ops::Add for Time {
    type Output = Time;

    fn add(self, other: Time) -> Time {
        let minutes = (self.hours + other.hours) * 60 + self.minutes + other.minutes;
        Time::from(minutes % (24 * 60))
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
        other.rank.cmp(&self.rank).then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Card {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

// 22. Boxed requires Display. Use that to write the default method, giving
// "[text]". (Lesson 140)
trait Boxed: Display {
    fn boxed(&self) -> String {
        format!("[{self}]")
    }
}

impl Boxed for i32 {}
impl Boxed for Time {}

// 23. Wrap a String so that its debug output never shows the text, only one *
// for each character. (Lesson 141)
struct Password(String);

impl fmt::Debug for Password {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", "*".repeat(self.0.chars().count()))
    }
}

// 24. Add two arrays of the same length, element by element. (Lesson 142)
fn add_arrays<const N: usize>(a: [i32; N], b: [i32; N]) -> [i32; N] {
    let mut result = [0; N];
    for i in 0..N {
        result[i] = a[i] + b[i];
    }
    result
}

// 25. Give every type that has Display a `shout` method, which answers in
// upper case with "!" at the end. Write the whole impl. (Lesson 143)
trait Shout {
    fn shout(&self) -> String;
}

impl<T: Display> Shout for T {
    fn shout(&self) -> String {
        format!("{}!", self.to_string().to_uppercase())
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
        text.trim().to_string()
    }
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

impl Filter for Limit {
    fn apply(&self, text: &str) -> String {
        let mut result = String::new();
        for (i, c) in text.chars().enumerate() {
            if i < self.0 {
                result.push(c);
            }
        }
        result
    }
}

fn run_filters(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}
