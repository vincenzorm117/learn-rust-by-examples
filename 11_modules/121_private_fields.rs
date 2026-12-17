// 121: Private struct fields
//
// Fields are private to the module too, even when the struct is `pub`. Outside
// code must then go through your functions, so you can guarantee that the
// value is always valid.
//
// Run: ./run 121

mod account {
    pub struct Percent {
        value: u8, // private
    }

    impl Percent {
        pub fn new(value: u8) -> Option<Percent> {
            if value <= 100 { Some(Percent { value }) } else { None }
        }

        pub fn value(&self) -> u8 {
            self.value
        }
    }
}

use account::Percent;

fn main() {
    if let Some(p) = Percent::new(80) {
        println!("{}", p.value());
    }
    println!("{}", Percent::new(120).is_none());

    // let cheat = Percent { value: 120 }; // ERROR E0451: field `value` is private
}

// TRY IT: make the field `pub` and see which protection disappears.
