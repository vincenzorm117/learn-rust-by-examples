// 178: Weak: references that do not own
//
// If two `Rc` values point at each other, neither count reaches zero and the
// memory leaks. `Weak` points to a value without keeping it alive. `upgrade`
// gives an `Option`, because the value may be gone.
//
// Run: ./run 178

use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Parent {
    name: String,
    children: RefCell<Vec<Rc<Child>>>, // owns its children
}

struct Child {
    parent: Weak<Parent>, // does not own its parent
}

impl Child {
    fn parent_name(&self) -> String {
        match self.parent.upgrade() {
            Some(parent) => parent.name.clone(),
            None => String::from("(gone)"),
        }
    }
}

fn main() {
    let parent = Rc::new(Parent { name: String::from("Ada"), children: RefCell::new(vec![]) });
    let child = Rc::new(Child { parent: Rc::downgrade(&parent) });
    parent.children.borrow_mut().push(Rc::clone(&child));

    println!("{} child, strong {}, weak {}",
        parent.children.borrow().len(), Rc::strong_count(&parent), Rc::weak_count(&parent));
    println!("{}", child.parent_name());

    drop(parent);
    println!("{}", child.parent_name());
}

// TRY IT: implement Drop for Parent to prove that it really is freed.
