// Worked answers for quiz 16: Smart pointers
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Take the String out of its box. (Lesson 170)
fn unbox(boxed: Box<String>) -> String {
    *boxed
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
        List::Node(value, Box::new(self))
    }

    fn to_vec(&self) -> Vec<i32> {
        let mut values = Vec::new();
        let mut current = self;
        while let List::Node(value, rest) = current {
            values.push(*value);
            current = rest;
        }
        values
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
        match self {
            Expr::Number(n) => *n,
            Expr::Add(a, b) => a.value() + b.value(),
            Expr::Multiply(a, b) => a.value() * b.value(),
        }
    }

    fn text(&self) -> String {
        match self {
            Expr::Number(n) => n.to_string(),
            Expr::Add(a, b) => format!("({} + {})", a.text(), b.text()),
            Expr::Multiply(a, b) => format!("({} * {})", a.text(), b.text()),
        }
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
        match &mut self.root {
            None => {
                let node = TreeNode { value, left: Tree::default(), right: Tree::default() };
                self.root = Some(Box::new(node));
                true
            }
            Some(node) if value < node.value => node.left.insert(value),
            Some(node) if value > node.value => node.right.insert(value),
            Some(_) => false,
        }
    }

    fn contains(&self, value: i32) -> bool {
        match &self.root {
            None => false,
            Some(node) if value < node.value => node.left.contains(value),
            Some(node) if value > node.value => node.right.contains(value),
            Some(_) => true,
        }
    }

    fn depth(&self) -> usize {
        match &self.root {
            None => 0,
            Some(node) => 1 + node.left.depth().max(node.right.depth()),
        }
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
        &self.inner
    }
}

impl<T> DerefMut for Tagged<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.inner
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
        self.log.borrow_mut().push(self.name);
    }
}

fn ordered_drops(log: &Log) {
    let guard = |name| Guard { name, log: Rc::clone(log) };
    let _a = guard("a");
    let _c = guard("c");
    let b = guard("b");
    drop(b);
}

// 7. Answer with `count` owners of one single shared String. (Lesson 174)
fn share(text: &str, count: usize) -> Vec<Rc<String>> {
    let first = Rc::new(text.to_string());
    let mut owners = Vec::new();
    for _ in 0..count {
        owners.push(Rc::clone(&first));
    }
    owners
}

// 8. Hand out the numbers 1, 2, 3 and so on. `next` takes only &self, so use
// the Cell. (Lesson 175)
struct Ids {
    last: Cell<u32>,
}

impl Ids {
    fn next(&self) -> u32 {
        self.last.set(self.last.get() + 1);
        self.last.get()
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
        self.messages.borrow_mut().push(message.to_string());
    }

    fn longest(&self) -> String {
        let messages = self.messages.borrow();
        messages.iter().max_by_key(|m| m.len()).cloned().unwrap_or_default()
    }
}

// 10. Add the number to the list, unless the list is being borrowed somewhere
// else at the moment. Answer with whether it worked, and never panic. (Lesson
// 176)
fn careful_push(list: &RefCell<Vec<i32>>, n: i32) -> bool {
    match list.try_borrow_mut() {
        Ok(mut list) => {
            list.push(n);
            true
        }
        Err(_) => false,
    }
}

// 11. Two people share one account. `join` gives a second person access to the
// same balance. `spend` changes nothing and answers false if there is not
// enough money. (Lesson 177)
struct Wallet {
    balance: Rc<RefCell<u32>>,
}

impl Wallet {
    fn new(balance: u32) -> Self {
        Wallet { balance: Rc::new(RefCell::new(balance)) }
    }

    fn join(&self) -> Wallet {
        Wallet { balance: Rc::clone(&self.balance) }
    }

    fn spend(&self, amount: u32) -> bool {
        let mut balance = self.balance.borrow_mut();
        if *balance < amount {
            return false;
        }
        *balance -= amount;
        true
    }

    fn balance(&self) -> u32 {
        *self.balance.borrow()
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
        let child = Rc::new(Folder {
            name: name.to_string(),
            parent: Rc::downgrade(parent),
            children: RefCell::new(Vec::new()),
        });
        parent.children.borrow_mut().push(Rc::clone(&child));
        child
    }

    fn path(&self) -> String {
        match self.parent.upgrade() {
            Some(parent) => format!("{}/{}", parent.path(), self.name),
            None => self.name.clone(),
        }
    }
}

// 13. Replace every space by an underscore, but copy the text only if it
// contains a space. (Lesson 179)
use std::borrow::Cow;

fn underscored(text: &str) -> Cow<'_, str> {
    if text.contains(' ') {
        Cow::Owned(text.replace(' ', "_"))
    } else {
        Cow::Borrowed(text)
    }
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
        self.listeners.borrow_mut().push(Rc::downgrade(listener));
    }

    fn notify(&self, event: &str) -> usize {
        let mut listeners = self.listeners.borrow_mut();
        listeners.retain(|listener| match listener.upgrade() {
            Some(listener) => {
                listener(event);
                true
            }
            None => false,
        });
        listeners.len()
    }
}
