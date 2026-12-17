// Worked answers for quiz 11: Modules
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Call the module's public function. (Lesson 119)
mod kitchen {
    pub fn soup() -> &'static str {
        "soup"
    }
}

fn order_soup() -> &'static str {
    kitchen::soup()
}

// 2. `secret` is private. Make it public, then call it. (Lesson 119)
mod vault {
    pub fn secret() -> i32 {
        1234
    }
}

fn open_vault() -> i32 {
    vault::secret()
}

// 3. Write a whole module `maths` with a public function `triple`, then call
// it. (Lesson 119)
mod maths {
    pub fn triple(n: i32) -> i32 {
        n * 3
    }
}

fn use_triple(n: i32) -> i32 {
    maths::triple(n)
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

use cat::name as cat_name;
use dog::name as dog_name;

fn both_names() -> String {
    format!("{} and {}", cat_name(), dog_name())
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
            if celsius < -273.15 { None } else { Some(Temperature { celsius }) }
        }

        pub fn celsius(&self) -> f64 {
            self.celsius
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
            super::area(width, height) * depth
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
        crate::box_volume() * 2 // twice the volume of the box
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

    pub use shelves::top::detail;
}

fn find_detail() -> &'static str {
    library::detail()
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
            Self { titles: Vec::new(), position: 0 }
        }

        pub fn add(&mut self, title: &str) -> bool {
            if title.is_empty() {
                return false;
            }
            self.titles.push(title.to_string());
            true
        }

        pub fn current(&self) -> Option<&str> {
            self.titles.get(self.position).map(|title| title.as_str())
        }

        pub fn skip(&mut self) {
            if !self.titles.is_empty() {
                self.position = (self.position + 1) % self.titles.len();
            }
        }
    }
}

// 10. Write a module `zoo` that contains two public modules, `birds` and
// `fish`. Each has a public `count` function, answering 3 and 5. `zoo` itself
// has a public `total` that calls both. (Lesson 123)
mod zoo {
    pub mod birds {
        pub fn count() -> u32 {
            3
        }
    }

    pub mod fish {
        pub fn count() -> u32 {
            5
        }
    }

    pub fn total() -> u32 {
        birds::count() + fish::count()
    }
}

/// Answer with the birds, the fish and the total.
fn zoo_numbers() -> (u32, u32, u32) {
    (zoo::birds::count(), zoo::fish::count(), zoo::total())
}
