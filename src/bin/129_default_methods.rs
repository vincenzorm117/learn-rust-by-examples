// 129: Default methods in traits
//
// A trait can supply a method body. Types get it for free and may override it.
// Default methods can call the required ones.
//
// Run: ./run 129

trait Greeter {
    fn name(&self) -> String; // required

    fn greet(&self) -> String {
        format!("Hello, {}", self.name())
    }
}

struct Person;
struct Robot;

impl Greeter for Person {
    fn name(&self) -> String {
        String::from("Ada")
    }
}

impl Greeter for Robot {
    fn name(&self) -> String {
        String::from("R2")
    }
    fn greet(&self) -> String {
        format!("BEEP {}", self.name())
    }
}

fn main() {
    println!("{}", Person.greet());
    println!("{}", Robot.greet());
}

// TRY IT: add a default method `greet_twice` that uses `greet`.
