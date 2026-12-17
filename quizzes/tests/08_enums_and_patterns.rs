// Quiz 8: Enums and pattern matching (lessons 082-096)
//
// Replace each todo!() with your own code, then run: ./quiz 8
// Check just one challenge, such as number 3: ./quiz 8 3
// Worked answers: quizzes/solutions/08_enums_and_patterns.rs

#![allow(unused)]

// 1. Answer with the South variant. (Lesson 082)
#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    North,
    East,
    South,
    West,
}

fn south() -> Direction {
    todo!()
}

// 2. Create a Write message containing the text "hi". (Lesson 083)
#[derive(Debug, PartialEq)]
enum Message {
    Quit,
    Write(String),
    Move { x: i32, y: i32 },
}

fn write_hi() -> Message {
    todo!()
}

// 3. Create a Move message that goes left by the given amount: x is negative
// and y is 0. (Lesson 083)
fn move_left(amount: i32) -> Message {
    todo!()
}

// 4. Turn right by a quarter: north becomes east, and so on round the compass.
// (Lesson 084)
fn turn_right(direction: Direction) -> Direction {
    todo!()
}

// 5. Describe a message: "quit", "write: hi" or "move: 3,-1". (Lesson 084)
fn describe_message(message: &Message) -> String {
    todo!()
}

// 6. Answer with "one", "two" or "three" for 1, 2 and 3, and "many" for
// everything else. (Lesson 085)
fn small_number(n: u32) -> &'static str {
    todo!()
}

// 7. How many days does the month have (1 to 12) in a normal year? Answer 0
// for any other number. (Lesson 086)
fn days_in_month(month: u32) -> u32 {
    todo!()
}

// 8. Give a grade with range patterns: 90 and up is 'A', 75 and up is 'B', 60
// and up is 'C', and anything lower is 'F'. (Lesson 086)
fn grade(score: u32) -> char {
    todo!()
}

// 9. What kind of character is it: "vowel", "letter", "digit" or "other"? Only
// lower case ASCII letters count as letters. (Lesson 086)
fn kind_of_char(c: char) -> &'static str {
    todo!()
}

// 10. Find the first even number, if there is one. (Lesson 087)
fn first_even(numbers: &[i32]) -> Option<i32> {
    todo!()
}

// 11. Add 1 to the number if there is one. Use match. (Lesson 087)
fn add_one_inside(n: Option<i32>) -> Option<i32> {
    todo!()
}

// 12. Do the same for doubling, but use a method instead of match. (Lesson
// 088)
fn double_inside(n: Option<i32>) -> Option<i32> {
    todo!()
}

// 13. Answer with the name, or "guest" if there is none. (Lesson 088)
fn name_or_guest(name: Option<&str>) -> &str {
    todo!()
}

// 14. Take the value out of the slot, leaving None behind. (Lesson 088)
fn empty_slot(slot: &mut Option<String>) -> Option<String> {
    todo!()
}

// 15. Answer with the nickname if there is one, otherwise with the first name,
// and None if both are missing. (Lesson 088)
fn what_to_call<'a>(nickname: Option<&'a str>, first_name: Option<&'a str>) -> Option<&'a str> {
    todo!()
}

// 16. Add the bonus to the score, but only if there is one. Use if let.
// (Lesson 089)
fn with_bonus(score: u32, bonus: Option<u32>) -> u32 {
    todo!()
}

// 17. Is there a name, and is it longer than 3 bytes? Try if let combined with
// &&. (Lesson 089)
fn has_long_name(name: Option<&str>) -> bool {
    todo!()
}

// 18. Pop characters off the end until the text is empty, collecting them in a
// new String. Use while let. (Lesson 090)
fn pop_all(mut text: String) -> String {
    let mut popped = String::new();
    todo!();
    popped
}

// 19. Answer with the part after the first ':', without spaces around it. Use
// let else to answer "none" when there is no ':'. (Lesson 091)
fn after_colon(line: &str) -> &str {
    todo!()
}

// 20. Compare two numbers with match guards: "equal", "double" if a is twice
// b, "half" if b is twice a, and otherwise "unrelated". (Lesson 092)
fn compare(a: i32, b: i32) -> &'static str {
    todo!()
}

// 21. For 1 to 9 answer "digit 7", for 10 to 99 answer "two digits: 42", and
// "too big" or "zero" for the rest. Use @. (Lesson 093)
fn size_label(n: u32) -> String {
    todo!()
}

// 22. Where is the point: "origin", "x axis", "y axis" or "elsewhere"? Match
// on the struct's fields. (Lesson 094)
struct Point {
    x: i32,
    y: i32,
}

fn locate(point: Point) -> &'static str {
    todo!()
}

// 23. Add the first and last number of the slice. A single number counts
// twice, and an empty slice gives 0. Use slice patterns. (Lesson 094)
fn ends_sum(numbers: &[i32]) -> i32 {
    todo!()
}

// 24. Answer with the user's name and email, taking them out of the struct
// without cloning. (Lesson 095)
struct User {
    name: String,
    email: String,
    age: u32,
}

fn name_and_email(user: User) -> (String, String) {
    todo!()
}

// 25. Is it a Move message that does not change y? Use matches!. (Lesson 096)
fn is_horizontal(message: &Message) -> bool {
    todo!()
}

// 26. Give the traffic light two methods. After red comes green, then yellow,
// then red again. (Lesson 096)
#[derive(Debug, Clone, Copy, PartialEq)]
enum Light {
    Red,
    Green,
    Yellow,
}

impl Light {
    fn next(self) -> Light {
        todo!()
    }

    /// Red lasts 30 seconds, green 25 and yellow 5.
    fn seconds(self) -> u32 {
        todo!()
    }
}

// 27. Compute the area of each shape. (Lesson 084)
enum Shape {
    Square(f64),
    Rectangle { width: f64, height: f64 },
    /// The three corners
    Triangle((f64, f64), (f64, f64), (f64, f64)),
}

/// For corners a, b and c, a triangle's area is half the absolute value of
/// (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)
fn area(shape: &Shape) -> f64 {
    todo!()
}

// 28. Parse a command: "go north", "go east", "wait 5" or "stop". Answer None
// for anything else, including a wait without a valid number. .parse().ok()
// gives an Option. (Lesson 091)
#[derive(Debug, PartialEq)]
enum Command {
    Go(Direction),
    Wait(u32),
    Stop,
}

fn parse_command(text: &str) -> Option<Command> {
    todo!()
}

// 29. A vending machine: in Idle, a coin leads to Ready with 1 coin. In Ready,
// another coin adds one, and a press leads to Idle if there are at least 2
// coins. Everything else changes nothing. (Lesson 096)
#[derive(Debug, Clone, Copy, PartialEq)]
enum Machine {
    Idle,
    Ready { coins: u32 },
}

#[derive(Clone, Copy)]
enum Action {
    InsertCoin,
    Press,
}

fn step(machine: Machine, action: Action) -> Machine {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_south() {
    assert_eq!(south(), Direction::South);
}

#[test]
fn c02_write_hi() {
    assert_eq!(write_hi(), Message::Write(String::from("hi")));
}

#[test]
fn c03_move_left() {
    assert_eq!(move_left(5), Message::Move { x: -5, y: 0 });
}

#[test]
fn c04_turn_right() {
    assert_eq!(turn_right(Direction::North), Direction::East);
    assert_eq!(turn_right(Direction::East), Direction::South);
    assert_eq!(turn_right(Direction::South), Direction::West);
    assert_eq!(turn_right(Direction::West), Direction::North);
}

#[test]
fn c05_describe_message() {
    assert_eq!(describe_message(&Message::Quit), "quit");
    assert_eq!(describe_message(&Message::Write(String::from("hi"))), "write: hi");
    assert_eq!(describe_message(&Message::Move { x: 3, y: -1 }), "move: 3,-1");
}

#[test]
fn c06_small_number() {
    assert_eq!(small_number(1), "one");
    assert_eq!(small_number(3), "three");
    assert_eq!(small_number(0), "many");
}

#[test]
fn c07_days_in_month() {
    assert_eq!(days_in_month(1), 31);
    assert_eq!(days_in_month(2), 28);
    assert_eq!(days_in_month(9), 30);
    assert_eq!(days_in_month(13), 0);
}

#[test]
fn c08_grade() {
    assert_eq!(grade(100), 'A');
    assert_eq!(grade(89), 'B');
    assert_eq!(grade(60), 'C');
    assert_eq!(grade(59), 'F');
}

#[test]
fn c09_kind_of_char() {
    assert_eq!(kind_of_char('e'), "vowel");
    assert_eq!(kind_of_char('x'), "letter");
    assert_eq!(kind_of_char('7'), "digit");
    assert_eq!(kind_of_char('X'), "other");
}

#[test]
fn c10_first_even() {
    assert_eq!(first_even(&[3, 8, 2]), Some(8));
    assert_eq!(first_even(&[3, 5]), None);
}

#[test]
fn c11_add_one_inside() {
    assert_eq!(add_one_inside(Some(4)), Some(5));
    assert_eq!(add_one_inside(None), None);
}

#[test]
fn c12_double_inside() {
    assert_eq!(double_inside(Some(4)), Some(8));
    assert_eq!(double_inside(None), None);
}

#[test]
fn c13_name_or_guest() {
    assert_eq!(name_or_guest(Some("Ada")), "Ada");
    assert_eq!(name_or_guest(None), "guest");
}

#[test]
fn c14_empty_slot() {
    let mut slot = Some(String::from("ticket"));
    assert_eq!(empty_slot(&mut slot), Some(String::from("ticket")));
    assert_eq!(slot, None);
}

#[test]
fn c15_what_to_call() {
    assert_eq!(what_to_call(Some("Al"), Some("Alan")), Some("Al"));
    assert_eq!(what_to_call(None, Some("Alan")), Some("Alan"));
    assert_eq!(what_to_call(None, None), None);
}

#[test]
fn c16_with_bonus() {
    assert_eq!(with_bonus(10, Some(5)), 15);
    assert_eq!(with_bonus(10, None), 10);
}

#[test]
fn c17_has_long_name() {
    assert!(has_long_name(Some("Grace")));
    assert!(!has_long_name(Some("Ada")));
    assert!(!has_long_name(None));
}

#[test]
fn c18_pop_all() {
    assert_eq!(pop_all(String::from("abc")), "cba");
    assert_eq!(pop_all(String::new()), "");
}

#[test]
fn c19_after_colon() {
    assert_eq!(after_colon("name: Ada"), "Ada");
    assert_eq!(after_colon("nothing"), "none");
}

#[test]
fn c20_compare() {
    assert_eq!(compare(3, 3), "equal");
    assert_eq!(compare(6, 3), "double");
    assert_eq!(compare(3, 6), "half");
    assert_eq!(compare(1, 5), "unrelated");
    assert_eq!(compare(0, 0), "equal");
}

#[test]
fn c21_size_label() {
    assert_eq!(size_label(7), "digit 7");
    assert_eq!(size_label(42), "two digits: 42");
    assert_eq!(size_label(100), "too big");
    assert_eq!(size_label(0), "zero");
}

#[test]
fn c22_locate() {
    assert_eq!(locate(Point { x: 0, y: 0 }), "origin");
    assert_eq!(locate(Point { x: 5, y: 0 }), "x axis");
    assert_eq!(locate(Point { x: 0, y: -2 }), "y axis");
    assert_eq!(locate(Point { x: 1, y: 1 }), "elsewhere");
}

#[test]
fn c23_ends_sum() {
    assert_eq!(ends_sum(&[1, 5, 9]), 10);
    assert_eq!(ends_sum(&[4]), 8);
    assert_eq!(ends_sum(&[]), 0);
}

#[test]
fn c24_name_and_email() {
    let user = User { name: String::from("Ada"), email: String::from("a@example.com"), age: 36 };
    assert_eq!(name_and_email(user), (String::from("Ada"), String::from("a@example.com")));
}

#[test]
fn c25_is_horizontal() {
    assert!(is_horizontal(&Message::Move { x: 3, y: 0 }));
    assert!(!is_horizontal(&Message::Move { x: 3, y: 1 }));
    assert!(!is_horizontal(&Message::Quit));
}

#[test]
fn c26_traffic_light() {
    assert_eq!(Light::Red.next(), Light::Green);
    assert_eq!(Light::Red.next().next().next(), Light::Red);
    assert_eq!(Light::Green.seconds() + Light::Yellow.seconds(), 30);
}

#[test]
fn c27_area() {
    assert_eq!(area(&Shape::Square(3.0)), 9.0);
    assert_eq!(area(&Shape::Rectangle { width: 2.0, height: 4.0 }), 8.0);
    assert_eq!(area(&Shape::Triangle((0.0, 0.0), (4.0, 0.0), (0.0, 3.0))), 6.0);
}

#[test]
fn c28_parse_command() {
    assert_eq!(parse_command("stop"), Some(Command::Stop));
    assert_eq!(parse_command("go north"), Some(Command::Go(Direction::North)));
    assert_eq!(parse_command("go east"), Some(Command::Go(Direction::East)));
    assert_eq!(parse_command("wait 5"), Some(Command::Wait(5)));
    assert_eq!(parse_command("wait long"), None);
    assert_eq!(parse_command("dance"), None);
}

#[test]
fn c29_step() {
    assert_eq!(step(Machine::Idle, Action::InsertCoin), Machine::Ready { coins: 1 });
    assert_eq!(step(Machine::Idle, Action::Press), Machine::Idle);
    assert_eq!(step(Machine::Ready { coins: 1 }, Action::InsertCoin), Machine::Ready { coins: 2 });
    assert_eq!(step(Machine::Ready { coins: 1 }, Action::Press), Machine::Ready { coins: 1 });
    assert_eq!(step(Machine::Ready { coins: 3 }, Action::Press), Machine::Idle);
}
