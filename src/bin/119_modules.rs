// 119: Modules and pub
//
// `mod` groups related items. Everything inside is private to the module
// unless marked `pub`. Paths use `::`.
//
// Run: ./run 119

mod kitchen {
    pub fn order(dish: &str) {
        println!("{}", prepare(dish));
    }

    // private: only usable inside `kitchen`
    fn prepare(dish: &str) -> String {
        format!("one {dish}, ready")
    }
}

fn main() {
    kitchen::order("soup");
    // kitchen::prepare("soup"); // ERROR E0603: function `prepare` is private
}

// TRY IT: add a second module `bar` with its own public `order` function and
// call both.
