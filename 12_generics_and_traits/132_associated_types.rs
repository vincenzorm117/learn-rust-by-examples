// 132: Associated types
//
// A trait can leave a type open for each implementation to fill in. Unlike a
// generic parameter, there is exactly one choice per implementing type. The
// standard `Iterator` trait uses this for its `Item`.
//
// Run: ./run 132

trait Container {
    type Item;

    fn first(&self) -> Option<Self::Item>;
}

struct Numbers(Vec<i32>);
struct Text(String);

impl Container for Numbers {
    type Item = i32;
    fn first(&self) -> Option<i32> {
        self.0.first().copied()
    }
}

impl Container for Text {
    type Item = char;
    fn first(&self) -> Option<char> {
        self.0.chars().next()
    }
}

fn main() {
    println!("{:?}", Numbers(vec![4, 5]).first());
    println!("{:?}", Text(String::from("hey")).first());
}

// TRY IT: add a `last` method to the trait and to both implementations.
