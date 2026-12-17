// 078: &self, &mut self and self
//
// The first parameter says what the method does with the value: `&self` reads
// it, `&mut self` changes it, and plain `self` consumes it. You can see this
// in the signature without reading the body.
//
// Run: ./run 78

struct Tally {
    count: u32,
}

impl Tally {
    fn current(&self) -> u32 {
        self.count
    }

    fn add(&mut self) {
        self.count += 1;
    }

    fn finish(self) -> String {
        format!("final count: {}", self.count)
    }
}

fn main() {
    let mut tally = Tally { count: 0 };
    tally.add(); // `&mut` is taken automatically
    tally.add();
    println!("{}", tally.current());

    println!("{}", tally.finish()); // moves the tally
    // tally.add(); // ERROR E0382: borrow of moved value
}

// TRY IT: remove `mut` from the variable. Which calls fail, and which still
// work?
