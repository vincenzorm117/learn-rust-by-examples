// Worked answers for quiz 8: Enums and pattern matching
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Answer with the South variant. (Lesson 082)
#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    North,
    East,
    South,
    West,
}

fn south() -> Direction {
    Direction::South
}

// 2. Create a Write message containing the text "hi". (Lesson 083)
#[derive(Debug, PartialEq)]
enum Message {
    Quit,
    Write(String),
    Move { x: i32, y: i32 },
}

fn write_hi() -> Message {
    Message::Write(String::from("hi"))
}

// 3. Create a Move message that goes left by the given amount: x is negative
// and y is 0. (Lesson 083)
fn move_left(amount: i32) -> Message {
    Message::Move { x: -amount, y: 0 }
}

// 4. Turn right by a quarter: north becomes east, and so on round the compass.
// (Lesson 084)
fn turn_right(direction: Direction) -> Direction {
    match direction {
        Direction::North => Direction::East,
        Direction::East => Direction::South,
        Direction::South => Direction::West,
        Direction::West => Direction::North,
    }
}

// 5. Describe a message: "quit", "write: hi" or "move: 3,-1". (Lesson 084)
fn describe_message(message: &Message) -> String {
    match message {
        Message::Quit => String::from("quit"),
        Message::Write(text) => format!("write: {text}"),
        Message::Move { x, y } => format!("move: {x},{y}"),
    }
}

// 6. Answer with "one", "two" or "three" for 1, 2 and 3, and "many" for
// everything else. (Lesson 085)
fn small_number(n: u32) -> &'static str {
    match n {
        1 => "one",
        2 => "two",
        3 => "three",
        _ => "many",
    }
}

// 7. How many days does the month have (1 to 12) in a normal year? Answer 0
// for any other number. (Lesson 086)
fn days_in_month(month: u32) -> u32 {
    match month {
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    }
}

// 8. Give a grade with range patterns: 90 and up is 'A', 75 and up is 'B', 60
// and up is 'C', and anything lower is 'F'. (Lesson 086)
fn grade(score: u32) -> char {
    match score {
        90.. => 'A',
        75..90 => 'B',
        60..75 => 'C',
        _ => 'F',
    }
}

// 9. What kind of character is it: "vowel", "letter", "digit" or "other"? Only
// lower case ASCII letters count as letters. (Lesson 086)
fn kind_of_char(c: char) -> &'static str {
    match c {
        'a' | 'e' | 'i' | 'o' | 'u' => "vowel",
        'a'..='z' => "letter",
        '0'..='9' => "digit",
        _ => "other",
    }
}

// 10. Find the first even number, if there is one. (Lesson 087)
fn first_even(numbers: &[i32]) -> Option<i32> {
    for &n in numbers {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

// 11. Add 1 to the number if there is one. Use match. (Lesson 087)
fn add_one_inside(n: Option<i32>) -> Option<i32> {
    match n {
        Some(n) => Some(n + 1),
        None => None,
    }
}

// 12. Do the same for doubling, but use a method instead of match. (Lesson
// 088)
fn double_inside(n: Option<i32>) -> Option<i32> {
    n.map(|n| n * 2)
}

// 13. Answer with the name, or "guest" if there is none. (Lesson 088)
fn name_or_guest(name: Option<&str>) -> &str {
    name.unwrap_or("guest")
}

// 14. Take the value out of the slot, leaving None behind. (Lesson 088)
fn empty_slot(slot: &mut Option<String>) -> Option<String> {
    slot.take()
}

// 15. Answer with the nickname if there is one, otherwise with the first name,
// and None if both are missing. (Lesson 088)
fn what_to_call<'a>(nickname: Option<&'a str>, first_name: Option<&'a str>) -> Option<&'a str> {
    nickname.or(first_name)
}

// 16. Add the bonus to the score, but only if there is one. Use if let.
// (Lesson 089)
fn with_bonus(score: u32, bonus: Option<u32>) -> u32 {
    if let Some(bonus) = bonus {
        score + bonus
    } else {
        score
    }
}

// 17. Is there a name, and is it longer than 3 bytes? Try if let combined with
// &&. (Lesson 089)
fn has_long_name(name: Option<&str>) -> bool {
    if let Some(name) = name
        && name.len() > 3
    {
        true
    } else {
        false
    }
}

// 18. Pop characters off the end until the text is empty, collecting them in a
// new String. Use while let. (Lesson 090)
fn pop_all(mut text: String) -> String {
    let mut popped = String::new();
    while let Some(c) = text.pop() {
        popped.push(c);
    }
    popped
}

// 19. Answer with the part after the first ':', without spaces around it. Use
// let else to answer "none" when there is no ':'. (Lesson 091)
fn after_colon(line: &str) -> &str {
    let Some((_, value)) = line.split_once(':') else {
        return "none";
    };
    value.trim()
}

// 20. Compare two numbers with match guards: "equal", "double" if a is twice
// b, "half" if b is twice a, and otherwise "unrelated". (Lesson 092)
fn compare(a: i32, b: i32) -> &'static str {
    match (a, b) {
        (a, b) if a == b => "equal",
        (a, b) if a == 2 * b => "double",
        (a, b) if b == 2 * a => "half",
        _ => "unrelated",
    }
}

// 21. For 1 to 9 answer "digit 7", for 10 to 99 answer "two digits: 42", and
// "too big" or "zero" for the rest. Use @. (Lesson 093)
fn size_label(n: u32) -> String {
    match n {
        0 => String::from("zero"),
        small @ 1..=9 => format!("digit {small}"),
        medium @ 10..=99 => format!("two digits: {medium}"),
        _ => String::from("too big"),
    }
}

// 22. Where is the point: "origin", "x axis", "y axis" or "elsewhere"? Match
// on the struct's fields. (Lesson 094)
struct Point {
    x: i32,
    y: i32,
}

fn locate(point: Point) -> &'static str {
    match point {
        Point { x: 0, y: 0 } => "origin",
        Point { y: 0, .. } => "x axis",
        Point { x: 0, .. } => "y axis",
        _ => "elsewhere",
    }
}

// 23. Add the first and last number of the slice. A single number counts
// twice, and an empty slice gives 0. Use slice patterns. (Lesson 094)
fn ends_sum(numbers: &[i32]) -> i32 {
    match numbers {
        [] => 0,
        [only] => only * 2,
        [first, .., last] => first + last,
    }
}

// 24. Answer with the user's name and email, taking them out of the struct
// without cloning. (Lesson 095)
struct User {
    name: String,
    email: String,
    age: u32,
}

fn name_and_email(user: User) -> (String, String) {
    let User { name, email, .. } = user;
    (name, email)
}

// 25. Is it a Move message that does not change y? Use matches!. (Lesson 096)
fn is_horizontal(message: &Message) -> bool {
    matches!(message, Message::Move { y: 0, .. })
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
        match self {
            Light::Red => Light::Green,
            Light::Green => Light::Yellow,
            Light::Yellow => Light::Red,
        }
    }

    /// Red lasts 30 seconds, green 25 and yellow 5.
    fn seconds(self) -> u32 {
        match self {
            Light::Red => 30,
            Light::Green => 25,
            Light::Yellow => 5,
        }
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
    match shape {
        Shape::Square(side) => side * side,
        Shape::Rectangle { width, height } => width * height,
        Shape::Triangle((ax, ay), (bx, by), (cx, cy)) => {
            ((bx - ax) * (cy - ay) - (cx - ax) * (by - ay)).abs() / 2.0
        }
    }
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
    if text == "stop" {
        return Some(Command::Stop);
    }
    let Some((verb, argument)) = text.split_once(' ') else {
        return None;
    };
    match (verb, argument) {
        ("go", "north") => Some(Command::Go(Direction::North)),
        ("go", "east") => Some(Command::Go(Direction::East)),
        ("wait", seconds) => match seconds.parse().ok() {
            Some(n) => Some(Command::Wait(n)),
            None => None,
        },
        _ => None,
    }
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
    match (machine, action) {
        (Machine::Idle, Action::InsertCoin) => Machine::Ready { coins: 1 },
        (Machine::Ready { coins }, Action::InsertCoin) => Machine::Ready { coins: coins + 1 },
        (Machine::Ready { coins: 2.. }, Action::Press) => Machine::Idle,
        (unchanged, Action::Press) => unchanged,
    }
}
