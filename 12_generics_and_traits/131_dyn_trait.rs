// 131: dyn Trait: choosing at run time
//
// Generics settle the type during compilation. `dyn Trait` keeps different
// types behind one kind of reference and finds the method while running, like
// a virtual call. It is needed for a list that mixes types. (`Box` owns a
// value on the heap; see lesson 170.)
//
// Run: ./run 131

trait Animal {
    fn sound(&self) -> &str;
}

struct Cat;
struct Cow;

impl Animal for Cat {
    fn sound(&self) -> &str {
        "meow"
    }
}

impl Animal for Cow {
    fn sound(&self) -> &str {
        "moo"
    }
}

fn speak(animal: &dyn Animal) {
    println!("{}", animal.sound());
}

fn main() {
    speak(&Cat);

    // let mixed = [Cat, Cow]; // ERROR E0308: expected `Cat`, found `Cow`
    let farm: Vec<Box<dyn Animal>> = vec![Box::new(Cat), Box::new(Cow)];
    for animal in &farm {
        println!("{}", animal.sound());
    }
}

// TRY IT: write a function that returns a Box<dyn Animal> chosen by a bool.
// Could impl Animal do this?
