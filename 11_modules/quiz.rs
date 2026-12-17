// Quiz 11: Modules (lessons 119-123)
//
// Replace each todo!() with your own code, then run: ./quiz 11
// Check just one challenge, such as number 3: ./quiz 11 3
// Worked answers: quiz_answers.rs, next to this file
//
// Some challenges ask you to make an item public. Until you do, code outside
// its module cannot use it.

#![allow(unused)]

// 1. Call the module's public function. (Lesson 119)
mod kitchen {
    pub fn soup() -> &'static str {
        "soup"
    }
}

fn order_soup() -> &'static str {
    todo!()
}

// 2. `secret` is private. Make it public, then call it. (Lesson 119)
mod vault {
    fn secret() -> i32 {
        1234
    }
}

fn open_vault() -> i32 {
    todo!()
}

// 3. Write a whole module `maths` with a public function `triple`, then call
// it. (Lesson 119)
// write the module here

fn use_triple(n: i32) -> i32 {
    todo!()
}

// 4. Two modules both have a function called `name`. Import both with `use`,
// giving at least one of them a new name, and answer with text like "cat and
// dog". (Lesson 120)
mod cat {
    pub fn name() -> &'static str {
        "cat"
    }
}

mod dog {
    pub fn name() -> &'static str {
        "dog"
    }
}

// write the `use` lines here

fn both_names() -> String {
    todo!()
}

// 5. Complete the module. The field stays private, so that no temperature
// below -273.15 can ever exist. `new` answers None for those. (Lesson 121)
mod climate {
    #[derive(Debug, PartialEq)]
    pub struct Temperature {
        celsius: f64,
    }

    impl Temperature {
        pub fn new(celsius: f64) -> Option<Temperature> {
            todo!()
        }

        pub fn celsius(&self) -> f64 {
            todo!()
        }
    }
}

// 6. `area` is in the outer module. Call it from the inner module, using
// super. (Lesson 123)
mod geometry {
    fn area(width: u32, height: u32) -> u32 {
        width * height
    }

    pub mod boxes {
        pub fn volume(width: u32, height: u32, depth: u32) -> u32 {
            todo!()
        }
    }
}

fn box_volume() -> u32 {
    geometry::boxes::volume(2, 3, 4)
}

// 7. Use a path starting with crate:: to call `box_volume`, from the challenge
// above, inside this module. (Lesson 123)
mod shipping {
    pub fn cost() -> u32 {
        todo!() // twice the volume of the box
    }
}

fn shipping_cost() -> u32 {
    shipping::cost()
}

// 8. The full path to `detail` is long. Add a `pub use` line in `library`,
// then call it as library::detail(). (Lesson 123)
mod library {
    pub mod shelves {
        pub mod top {
            pub fn detail() -> &'static str {
                "found it"
            }
        }
    }

    // write the `pub use` line here
}

fn find_detail() -> &'static str {
    todo!()
}

// 9. Complete a playlist with private fields. `add` refuses empty titles by
// answering false. `current` is None for an empty playlist, and `skip` goes to
// the next title, starting over after the last. (Lesson 121)
mod music {
    pub struct Playlist {
        titles: Vec<String>,
        position: usize,
    }

    impl Playlist {
        pub fn new() -> Self {
            todo!()
        }

        pub fn add(&mut self, title: &str) -> bool {
            todo!()
        }

        pub fn current(&self) -> Option<&str> {
            todo!()
        }

        pub fn skip(&mut self) {
            todo!()
        }
    }
}

// 10. Write a module `zoo` that contains two public modules, `birds` and
// `fish`. Each has a public `count` function, answering 3 and 5. `zoo` itself
// has a public `total` that calls both. (Lesson 123)
// write the modules here

/// Answer with the birds, the fish and the total.
fn zoo_numbers() -> (u32, u32, u32) {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_soup() {
    assert_eq!(order_soup(), "soup");
}

#[test]
fn c02_secret() {
    assert_eq!(open_vault(), 1234);
}

#[test]
fn c03_triple() {
    assert_eq!(use_triple(5), 15);
}

#[test]
fn c04_name() {
    assert_eq!(both_names(), "cat and dog");
}

#[test]
fn c05_temperature() {
    assert_eq!(climate::Temperature::new(20.0).unwrap().celsius(), 20.0);
    assert_eq!(climate::Temperature::new(-300.0), None);
}

#[test]
fn c06_area() {
    assert_eq!(box_volume(), 24);
}

#[test]
fn c07_cost() {
    assert_eq!(shipping_cost(), 48);
}

#[test]
fn c08_detail() {
    assert_eq!(find_detail(), "found it");
}

#[test]
fn c09_playlist() {
    let mut playlist = music::Playlist::new();
    assert_eq!(playlist.current(), None);
    playlist.skip();
    assert!(playlist.add("one"));
    assert!(playlist.add("two"));
    assert!(!playlist.add(""));
    assert_eq!(playlist.current(), Some("one"));
    playlist.skip();
    assert_eq!(playlist.current(), Some("two"));
    playlist.skip();
    assert_eq!(playlist.current(), Some("one"));
}

#[test]
fn c10_module_tree() {
    assert_eq!(zoo_numbers(), (3, 5, 8));
}
