// Quiz 7: Structs (lessons 073-081)
//
// Replace each todo!() with your own code, then run: ./quiz 7
// Check just one challenge, such as number 3: ./quiz 7 3
// Worked answers: quiz_answers.rs, next to this file

#![allow(unused)]

// 1. Create a Book with the title "Dune" and 612 pages. (Lesson 073)
#[derive(Debug, Clone, PartialEq)]
struct Book {
    title: String,
    pages: u32,
}

fn make_dune() -> Book {
    todo!()
}

// 2. Describe a book, like "Dune (612 pages)". (Lesson 073)
fn describe_book(book: &Book) -> String {
    todo!()
}

// 3. Add pages to the book you are lent. (Lesson 074)
fn add_pages(book: &mut Book, extra: u32) {
    todo!()
}

// 4. Change the title to upper case, in place. (Lesson 074)
fn shout_title(book: &mut Book) {
    todo!()
}

// 5. Build a Book from the parameters, using the field shorthand. (Lesson 075)
fn new_book(title: String, pages: u32) -> Book {
    todo!()
}

// 6. Copy all settings from `base`, but with muted set to true. Use the ..
// syntax. (Lesson 075)
#[derive(Debug, Clone, Copy, PartialEq)]
struct Settings {
    volume: u8,
    speed: u8,
    muted: bool,
}

fn muted(base: Settings) -> Settings {
    todo!()
}

// 7. Convert kilometers to meters. (Lesson 076)
#[derive(Debug, PartialEq)]
struct Kilometers(f64);

#[derive(Debug, PartialEq)]
struct Meters(f64);

fn to_meters(distance: Kilometers) -> Meters {
    todo!()
}

// 8. Write the area method. (Lesson 077)
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        todo!()
    }
}

// 9. Write two more methods. Methods may be spread over several impl blocks.
// (Lesson 077)
impl Rectangle {
    fn is_square(&self) -> bool {
        todo!()
    }

    /// Is this rectangle's area larger than that of `other`? Call `area`.
    fn is_larger_than(&self, other: &Rectangle) -> bool {
        todo!()
    }
}

// 10. Complete the counter. `finish` uses it up and gives back the final
// count. (Lesson 078)
struct Counter {
    count: u32,
}

impl Counter {
    fn add(&mut self, amount: u32) {
        todo!()
    }

    fn finish(self) -> u32 {
        todo!()
    }
}

// 11. Write the method's entire signature and body: `rename` changes the name
// to the given &str. (Lesson 078)
struct Pet {
    name: String,
}

impl Pet {
    // write `rename` here
}

fn rename_pet(mut pet: Pet) -> Pet {
    todo!("call pet.rename(\"Rex\") here");
    pet
}

// 12. Write both constructors. The second should call the first. (Lesson 079)
#[derive(Debug, PartialEq)]
struct Circle {
    radius: f64,
}

impl Circle {
    fn new(radius: f64) -> Self {
        todo!()
    }

    fn from_diameter(diameter: f64) -> Self {
        todo!()
    }
}

// 13. Add the attribute that makes {:?} work for Point. Then produce the debug
// text. (Lesson 080)
// add the attribute here
struct Point {
    x: i32,
    y: i32,
}

fn debug_point(p: Point) -> String {
    todo!()
}

// 14. Answer with how many of the colours are equal to the wanted one. Add
// what Colour needs to be compared with ==. (Lesson 081)
// add the attribute here
struct Colour(u8, u8, u8);

fn count_colour(colours: &[Colour], wanted: &Colour) -> usize {
    todo!()
}

// 15. Answer with the template twice, the second time with its name changed to
// "copy". Add what Template needs to be cloned. (Lesson 081)
// add the attribute here
struct Template {
    name: String,
    size: u32,
}

fn duplicate(template: Template) -> (Template, Template) {
    todo!()
}

// 16. Complete the account. `withdraw` takes nothing out and answers false
// when there is not enough money. (Lesson 079)
struct Account {
    owner: String,
    balance: u32,
}

impl Account {
    /// A new account starts with a balance of 0.
    fn open(owner: &str) -> Self {
        todo!()
    }

    fn deposit(&mut self, amount: u32) {
        todo!()
    }

    fn withdraw(&mut self, amount: u32) -> bool {
        todo!()
    }
}

// 17. Move `amount` from one account to the other, but only if there is
// enough. Answer with whether it worked. (Lesson 074)
fn transfer(from: &mut Account, to: &mut Account, amount: u32) -> bool {
    todo!()
}

// 18. Complete the methods of a 2D vector. `plus` gives a new vector, and
// `scale` changes this one. (Lesson 077)
#[derive(Debug, Clone, Copy, PartialEq)]
struct Vector {
    x: f64,
    y: f64,
}

impl Vector {
    fn length(&self) -> f64 {
        todo!()
    }

    fn plus(&self, other: &Vector) -> Vector {
        todo!()
    }

    fn scale(&mut self, factor: f64) {
        todo!()
    }
}

// 19. Methods that take self and give it back can be chained. Complete this
// builder so that the last function works. (Lesson 078)
struct Email {
    to: String,
    subject: String,
    urgent: bool,
}

impl Email {
    fn to(address: &str) -> Email {
        Email { to: address.to_string(), subject: String::new(), urgent: false }
    }

    fn subject(mut self, subject: &str) -> Email {
        todo!()
    }

    fn urgent(mut self) -> Email {
        todo!()
    }
}

fn warning_email() -> Email {
    todo!("to ops@example.com, with the subject Disk full, and urgent")
}

// 20. Find the student with the highest score. The slice is never empty, and
// no two scores are equal. (Lesson 077)
struct Student {
    name: String,
    score: u32,
}

fn top_student(students: &[Student]) -> &Student {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_make_dune() {
    assert_eq!(make_dune(), Book { title: String::from("Dune"), pages: 612 });
}

#[test]
fn c02_describe_book() {
    assert_eq!(describe_book(&make_dune()), "Dune (612 pages)");
}

#[test]
fn c03_add_pages() {
    let mut book = make_dune();
    add_pages(&mut book, 8);
    assert_eq!(book.pages, 620);
}

#[test]
fn c04_shout_title() {
    let mut book = make_dune();
    shout_title(&mut book);
    assert_eq!(book.title, "DUNE");
}

#[test]
fn c05_new_book() {
    assert_eq!(new_book(String::from("Emma"), 474).title, "Emma");
}

#[test]
fn c06_muted() {
    assert_eq!(muted(Settings { volume: 3, speed: 2, muted: false }), Settings { volume: 3, speed: 2, muted: true });
}

#[test]
fn c07_to_meters() {
    assert_eq!(to_meters(Kilometers(1.5)), Meters(1500.0));
}

#[test]
fn c08_area() {
    assert_eq!((Rectangle { width: 3, height: 4 }).area(), 12);
}

#[test]
fn c09_is_square() {
    let square = Rectangle { width: 3, height: 3 };
    let flat = Rectangle { width: 8, height: 1 };
    assert!(square.is_square());
    assert!(!flat.is_square());
    assert!(square.is_larger_than(&flat));
    assert!(!flat.is_larger_than(&square));
}

#[test]
fn c10_counter() {
    let mut counter = Counter { count: 1 };
    counter.add(4);
    counter.add(5);
    assert_eq!(counter.finish(), 10);
}

#[test]
fn c11_rename() {
    assert_eq!(rename_pet(Pet { name: String::from("Spot") }).name, "Rex");
}

#[test]
fn c12_circle_constructors() {
    assert_eq!(Circle::new(2.0), Circle { radius: 2.0 });
    assert_eq!(Circle::from_diameter(3.0), Circle { radius: 1.5 });
}

#[test]
fn c13_debug_point() {
    assert_eq!(debug_point(Point { x: 1, y: -2 }), "Point { x: 1, y: -2 }");
}

#[test]
fn c14_count_colour() {
    assert_eq!(count_colour(&[Colour(1, 1, 1), Colour(2, 2, 2), Colour(1, 1, 1)], &Colour(1, 1, 1)), 2);
}

#[test]
fn c15_duplicate() {
    let (a, b) = duplicate(Template { name: String::from("base"), size: 7 });
    assert_eq!((a.name.as_str(), a.size), ("base", 7));
    assert_eq!((b.name.as_str(), b.size), ("copy", 7));
}

#[test]
fn c16_bank_account() {
    let mut account = Account::open("Ada");
    assert_eq!(account.owner, "Ada");
    account.deposit(50);
    assert!(account.withdraw(20));
    assert!(!account.withdraw(31));
    assert_eq!(account.balance, 30);
}

#[test]
fn c17_transfer() {
    let mut a = Account { owner: String::from("a"), balance: 10 };
    let mut b = Account { owner: String::from("b"), balance: 0 };
    assert!(transfer(&mut a, &mut b, 7));
    assert!(!transfer(&mut a, &mut b, 7));
    assert_eq!((a.balance, b.balance), (3, 7));
}

#[test]
fn c18_vector_methods() {
    let mut v = Vector { x: 3.0, y: 4.0 };
    assert_eq!(v.length(), 5.0);
    assert_eq!(v.plus(&Vector { x: 1.0, y: -1.0 }), Vector { x: 4.0, y: 3.0 });
    v.scale(2.0);
    assert_eq!(v, Vector { x: 6.0, y: 8.0 });
}

#[test]
fn c19_to() {
    let email = warning_email();
    assert_eq!(email.to, "ops@example.com");
    assert_eq!(email.subject, "Disk full");
    assert!(email.urgent);
}

#[test]
fn c20_top_student() {
    let students = [
        Student { name: String::from("Ada"), score: 80 },
        Student { name: String::from("Alan"), score: 95 },
        Student { name: String::from("Grace"), score: 90 },
    ];
    assert_eq!(top_student(&students).name, "Alan");
}
