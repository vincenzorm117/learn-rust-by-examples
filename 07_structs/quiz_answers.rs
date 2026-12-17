// Worked answers for quiz 7: Structs
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Create a Book with the title "Dune" and 612 pages. (Lesson 073)
#[derive(Debug, Clone, PartialEq)]
struct Book {
    title: String,
    pages: u32,
}

fn make_dune() -> Book {
    Book { title: String::from("Dune"), pages: 612 }
}

// 2. Describe a book, like "Dune (612 pages)". (Lesson 073)
fn describe_book(book: &Book) -> String {
    format!("{} ({} pages)", book.title, book.pages)
}

// 3. Add pages to the book you are lent. (Lesson 074)
fn add_pages(book: &mut Book, extra: u32) {
    book.pages += extra;
}

// 4. Change the title to upper case, in place. (Lesson 074)
fn shout_title(book: &mut Book) {
    book.title = book.title.to_uppercase();
}

// 5. Build a Book from the parameters, using the field shorthand. (Lesson 075)
fn new_book(title: String, pages: u32) -> Book {
    Book { title, pages }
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
    Settings { muted: true, ..base }
}

// 7. Convert kilometers to meters. (Lesson 076)
#[derive(Debug, PartialEq)]
struct Kilometers(f64);

#[derive(Debug, PartialEq)]
struct Meters(f64);

fn to_meters(distance: Kilometers) -> Meters {
    Meters(distance.0 * 1000.0)
}

// 8. Write the area method. (Lesson 077)
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

// 9. Write two more methods. Methods may be spread over several impl blocks.
// (Lesson 077)
impl Rectangle {
    fn is_square(&self) -> bool {
        self.width == self.height
    }

    /// Is this rectangle's area larger than that of `other`? Call `area`.
    fn is_larger_than(&self, other: &Rectangle) -> bool {
        self.area() > other.area()
    }
}

// 10. Complete the counter. `finish` uses it up and gives back the final
// count. (Lesson 078)
struct Counter {
    count: u32,
}

impl Counter {
    fn add(&mut self, amount: u32) {
        self.count += amount;
    }

    fn finish(self) -> u32 {
        self.count
    }
}

// 11. Write the method's entire signature and body: `rename` changes the name
// to the given &str. (Lesson 078)
struct Pet {
    name: String,
}

impl Pet {
    fn rename(&mut self, name: &str) {
        self.name = name.to_string();
    }
}

fn rename_pet(mut pet: Pet) -> Pet {
    pet.rename("Rex");
    pet
}

// 12. Write both constructors. The second should call the first. (Lesson 079)
#[derive(Debug, PartialEq)]
struct Circle {
    radius: f64,
}

impl Circle {
    fn new(radius: f64) -> Self {
        Self { radius }
    }

    fn from_diameter(diameter: f64) -> Self {
        Self::new(diameter / 2.0)
    }
}

// 13. Add the attribute that makes {:?} work for Point. Then produce the debug
// text. (Lesson 080)
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn debug_point(p: Point) -> String {
    format!("{p:?}")
}

// 14. Answer with how many of the colours are equal to the wanted one. Add
// what Colour needs to be compared with ==. (Lesson 081)
#[derive(PartialEq)]
struct Colour(u8, u8, u8);

fn count_colour(colours: &[Colour], wanted: &Colour) -> usize {
    let mut count = 0;
    for colour in colours {
        if colour == wanted {
            count += 1;
        }
    }
    count
}

// 15. Answer with the template twice, the second time with its name changed to
// "copy". Add what Template needs to be cloned. (Lesson 081)
#[derive(Clone)]
struct Template {
    name: String,
    size: u32,
}

fn duplicate(template: Template) -> (Template, Template) {
    let mut copy = template.clone();
    copy.name = String::from("copy");
    (template, copy)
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
        Self { owner: owner.to_string(), balance: 0 }
    }

    fn deposit(&mut self, amount: u32) {
        self.balance += amount;
    }

    fn withdraw(&mut self, amount: u32) -> bool {
        if amount > self.balance {
            return false;
        }
        self.balance -= amount;
        true
    }
}

// 17. Move `amount` from one account to the other, but only if there is
// enough. Answer with whether it worked. (Lesson 074)
fn transfer(from: &mut Account, to: &mut Account, amount: u32) -> bool {
    if !from.withdraw(amount) {
        return false;
    }
    to.deposit(amount);
    true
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
        (self.x * self.x + self.y * self.y).sqrt()
    }

    fn plus(&self, other: &Vector) -> Vector {
        Vector { x: self.x + other.x, y: self.y + other.y }
    }

    fn scale(&mut self, factor: f64) {
        self.x *= factor;
        self.y *= factor;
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
        self.subject = subject.to_string();
        self
    }

    fn urgent(mut self) -> Email {
        self.urgent = true;
        self
    }
}

fn warning_email() -> Email {
    Email::to("ops@example.com").subject("Disk full").urgent()
}

// 20. Find the student with the highest score. The slice is never empty, and
// no two scores are equal. (Lesson 077)
struct Student {
    name: String,
    score: u32,
}

fn top_student(students: &[Student]) -> &Student {
    let mut best = &students[0];
    for student in students {
        if student.score > best.score {
            best = student;
        }
    }
    best
}
