// 177: Rc<RefCell<T>>: shared and changeable
//
// `Rc` allows several owners and `RefCell` allows changes. Together they give
// objects that work much like those in Python or Java. Try simpler ownership
// first, since this moves errors from compile time to run time.
//
// Run: ./run 177

use std::cell::RefCell;
use std::rc::Rc;

struct Player {
    name: String,
    team_score: Rc<RefCell<u32>>,
}

impl Player {
    fn scores(&self, points: u32) {
        *self.team_score.borrow_mut() += points;
        println!("{} scores {points}", self.name);
    }
}

fn main() {
    let score = Rc::new(RefCell::new(0));
    let ada = Player { name: String::from("Ada"), team_score: Rc::clone(&score) };
    let bob = Player { name: String::from("Bob"), team_score: Rc::clone(&score) };

    ada.scores(2);
    bob.scores(3);
    println!("team total: {}", score.borrow());
}

// TRY IT: the number is Copy, so which simpler type could replace RefCell
// here? Try it.
