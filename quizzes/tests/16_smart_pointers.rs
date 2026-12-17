// Quiz 16: Smart pointers (lessons 170-179)
//
// Replace each todo!() with your own code, then run: ./quiz 16
// Check just one challenge, such as number 3: ./quiz 16 3
// Worked answers: quizzes/solutions/16_smart_pointers.rs

#![allow(unused)]

// 1. Take the String out of its box. (Lesson 170)
fn unbox(boxed: Box<String>) -> String {
    todo!()
}

// 2. Complete the linked list. `push_front` puts a new node before the others,
// and `to_vec` collects all values from front to back. (Lesson 171)
#[derive(Debug)]
enum List {
    Empty,
    Node(i32, Box<List>),
}

impl List {
    fn push_front(self, value: i32) -> List {
        todo!()
    }

    fn to_vec(&self) -> Vec<i32> {
        todo!()
    }
}

// 3. Evaluate an expression tree, and show it as text with parentheses around
// every operation, like "((1 + 2) * 3)". (Lesson 171)
enum Expr {
    Number(i32),
    Add(Box<Expr>, Box<Expr>),
    Multiply(Box<Expr>, Box<Expr>),
}

impl Expr {
    fn value(&self) -> i32 {
        todo!()
    }

    fn text(&self) -> String {
        todo!()
    }
}

// 4. Complete a sorted tree. `insert` ignores values that are already there
// and answers whether it added something. `depth` is 0 for an empty tree.
// (Lesson 171)
#[derive(Default)]
struct Tree {
    root: Option<Box<TreeNode>>,
}

struct TreeNode {
    value: i32,
    left: Tree,
    right: Tree,
}

impl Tree {
    fn insert(&mut self, value: i32) -> bool {
        todo!()
    }

    fn contains(&self, value: i32) -> bool {
        todo!()
    }

    fn depth(&self) -> usize {
        todo!()
    }
}

// 5. Implement Deref and DerefMut, so that a Tagged<T> can be used like the T
// inside it. (Lesson 172)
use std::ops::{Deref, DerefMut};

struct Tagged<T> {
    tag: u32,
    inner: T,
}

impl<T> Deref for Tagged<T> {
    type Target = T;

    fn deref(&self) -> &T {
        todo!()
    }
}

impl<T> DerefMut for Tagged<T> {
    fn deref_mut(&mut self) -> &mut T {
        todo!()
    }
}

// 6. When a Guard is dropped, it adds its name to the shared log. Then write
// `ordered_drops`: create the guards "a", "b" and "c" so that they are dropped
// in exactly the order b, c, a. (Lesson 173)
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

type Log = Rc<RefCell<Vec<&'static str>>>;

struct Guard {
    name: &'static str,
    log: Log,
}

impl Drop for Guard {
    fn drop(&mut self) {
        todo!()
    }
}

fn ordered_drops(log: &Log) {
    let guard = |name| Guard { name, log: Rc::clone(log) };
    todo!()
}

// 7. Answer with `count` owners of one single shared String. (Lesson 174)
fn share(text: &str, count: usize) -> Vec<Rc<String>> {
    todo!()
}

// 8. Hand out the numbers 1, 2, 3 and so on. `next` takes only &self, so use
// the Cell. (Lesson 175)
struct Ids {
    last: Cell<u32>,
}

impl Ids {
    fn next(&self) -> u32 {
        todo!()
    }
}

// 9. A Recorder keeps every message, although `record` takes only &self.
// `longest` answers with a copy of the longest message, or an empty String.
// (Lesson 176)
#[derive(Default)]
struct Recorder {
    messages: RefCell<Vec<String>>,
}

impl Recorder {
    fn record(&self, message: &str) {
        todo!()
    }

    fn longest(&self) -> String {
        todo!()
    }
}

// 10. Add the number to the list, unless the list is being borrowed somewhere
// else at the moment. Answer with whether it worked, and never panic. (Lesson
// 176)
fn careful_push(list: &RefCell<Vec<i32>>, n: i32) -> bool {
    todo!()
}

// 11. Two people share one account. `join` gives a second person access to the
// same balance. `spend` changes nothing and answers false if there is not
// enough money. (Lesson 177)
struct Wallet {
    balance: Rc<RefCell<u32>>,
}

impl Wallet {
    fn new(balance: u32) -> Self {
        todo!()
    }

    fn join(&self) -> Wallet {
        todo!()
    }

    fn spend(&self, amount: u32) -> bool {
        todo!()
    }

    fn balance(&self) -> u32 {
        todo!()
    }
}

// 12. Folders own their subfolders, and know their parent through a Weak.
// `add` creates a subfolder, and `path` gives text like "home/docs/rust",
// starting from the outermost folder that still exists. (Lesson 178)
struct Folder {
    name: String,
    parent: Weak<Folder>,
    children: RefCell<Vec<Rc<Folder>>>,
}

impl Folder {
    fn root(name: &str) -> Rc<Folder> {
        Rc::new(Folder {
            name: name.to_string(),
            parent: Weak::new(), // points to nothing
            children: RefCell::new(Vec::new()),
        })
    }

    fn add(parent: &Rc<Folder>, name: &str) -> Rc<Folder> {
        todo!()
    }

    fn path(&self) -> String {
        todo!()
    }
}

// 13. Replace every space by an underscore, but copy the text only if it
// contains a space. (Lesson 179)
use std::borrow::Cow;

fn underscored(text: &str) -> Cow<'_, str> {
    todo!()
}

// 14. A Subject tells all its listeners about every event, by calling them
// with the text. It holds them weakly: a listener that no longer exists is
// skipped and removed. `notify` answers with how many were told. (Lesson 177)
type Listener = dyn Fn(&str);

#[derive(Default)]
struct Subject {
    listeners: RefCell<Vec<Weak<Listener>>>,
}

impl Subject {
    fn subscribe(&self, listener: &Rc<Listener>) {
        todo!()
    }

    fn notify(&self, event: &str) -> usize {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_unbox() {
    assert_eq!(unbox(Box::new(String::from("hi"))), "hi");
}

#[test]
fn c02_linked_list() {
    let list = List::Empty.push_front(3).push_front(2).push_front(1);
    assert_eq!(list.to_vec(), [1, 2, 3]);
    assert_eq!(List::Empty.to_vec(), []);
}

#[test]
fn c03_expression_tree() {
    let number = |n| Box::new(Expr::Number(n));
    let tree = Expr::Multiply(Box::new(Expr::Add(number(1), number(2))), number(3));
    assert_eq!(tree.value(), 9);
    assert_eq!(tree.text(), "((1 + 2) * 3)");
}

#[test]
fn c04_search_tree() {
    let mut tree = Tree::default();
    assert_eq!(tree.depth(), 0);
    for n in [5, 2, 8, 9] {
        assert!(tree.insert(n));
    }
    assert!(!tree.insert(8));
    assert!(tree.contains(9));
    assert!(!tree.contains(3));
    assert_eq!(tree.depth(), 3);
}

#[test]
fn c05_deref_wrapper() {
    let mut list = Tagged { tag: 7, inner: vec![3, 1, 2] };
    list.sort();
    list.push(9);
    assert_eq!(list.len(), 4);
    assert_eq!(*list, vec![1, 2, 3, 9]);
}

#[test]
fn c06_drop_order() {
    let log = Log::default();
    ordered_drops(&log);
    assert_eq!(*log.borrow(), ["b", "c", "a"]);
}

#[test]
fn c07_share() {
    let owners = share("x", 3);
    assert_eq!(owners.len(), 3);
    assert_eq!(Rc::strong_count(&owners[0]), 3);
    assert!(Rc::ptr_eq(&owners[0], &owners[2]));
}

#[test]
fn c08_cell_ids() {
    let ids = Ids { last: Cell::new(0) };
    assert_eq!((ids.next(), ids.next(), ids.next()), (1, 2, 3));
}

#[test]
fn c09_recorder() {
    let recorder = Recorder::default();
    assert_eq!(recorder.longest(), "");
    recorder.record("ab");
    recorder.record("abcd");
    recorder.record("c");
    assert_eq!(recorder.longest(), "abcd");
    assert_eq!(recorder.messages.borrow().len(), 3);
}

#[test]
fn c10_careful_push() {
    let list = RefCell::new(vec![1]);
    assert!(careful_push(&list, 2));
    let reader = list.borrow();
    assert!(!careful_push(&list, 3));
    assert_eq!(*reader, vec![1, 2]);
}

#[test]
fn c11_shared_account() {
    let ada = Wallet::new(100);
    let bob = ada.join();
    assert!(bob.spend(70));
    assert!(!ada.spend(31));
    assert_eq!((ada.balance(), bob.balance()), (30, 30));
}

#[test]
fn c12_folder_tree() {
    let home = Folder::root("home");
    let docs = Folder::add(&home, "docs");
    let rust = Folder::add(&docs, "rust");
    assert_eq!(rust.path(), "home/docs/rust");
    assert_eq!(home.children.borrow().len(), 1);
    assert_eq!(Rc::strong_count(&home), 1);
    drop(home);
    assert_eq!(rust.path(), "docs/rust");
}

#[test]
fn c13_underscored() {
    assert!(matches!(underscored("a b"), Cow::Owned(text) if text == "a_b"));
    assert!(matches!(underscored("ab"), Cow::Borrowed("ab")));
}

#[test]
fn c14_observers() {
    let heard = Rc::new(RefCell::new(Vec::new()));
    let make = |name: &'static str| -> Rc<Listener> {
        let heard = Rc::clone(&heard);
        Rc::new(move |event: &str| heard.borrow_mut().push(format!("{name}:{event}")))
    };
    let (a, b) = (make("a"), make("b"));
    let subject = Subject::default();
    subject.subscribe(&a);
    subject.subscribe(&b);
    assert_eq!(subject.notify("x"), 2);
    drop(a);
    assert_eq!(subject.notify("y"), 1);
    assert_eq!(*heard.borrow(), ["a:x", "b:x", "b:y"]);
    assert_eq!(subject.listeners.borrow().len(), 1);
}
