// 171: Types that contain themselves
//
// A type that directly contained itself would be infinitely large. A `Box` has
// a fixed size whatever it points to, so it breaks the cycle.
//
// Run: ./run 171

// enum Endless { Node(i32, Endless), End } // ERROR E0072: recursive type has infinite size

enum Tree {
    Leaf,
    Node(Box<Tree>, i32, Box<Tree>),
}

impl Tree {
    fn insert(self, new: i32) -> Tree {
        match self {
            Tree::Leaf => Tree::Node(Box::new(Tree::Leaf), new, Box::new(Tree::Leaf)),
            Tree::Node(left, value, right) if new < value => {
                Tree::Node(Box::new(left.insert(new)), value, right)
            }
            Tree::Node(left, value, right) => {
                Tree::Node(left, value, Box::new(right.insert(new)))
            }
        }
    }

    fn print(&self) {
        if let Tree::Node(left, value, right) = self {
            left.print();
            print!("{value} ");
            right.print();
        }
    }
}

fn main() {
    let mut tree = Tree::Leaf;
    for n in [5, 2, 8, 1, 9] {
        tree = tree.insert(n);
    }
    tree.print(); // in order
    println!();
}

// TRY IT: add a method that returns the depth of the tree.
