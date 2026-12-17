// 133: Constants and functions on traits
//
// Traits can also require constants, and functions without `self`. Generic
// code reaches them through the type: `T::NAME`.
//
// Run: ./run 133

trait Unit {
    const SYMBOL: &'static str; // 'static is covered in lesson 148
    fn from_base(value: f64) -> f64;
}

struct Kilometers;
struct Miles;

impl Unit for Kilometers {
    const SYMBOL: &'static str = "km";
    fn from_base(meters: f64) -> f64 {
        meters / 1000.0
    }
}

impl Unit for Miles {
    const SYMBOL: &'static str = "mi";
    fn from_base(meters: f64) -> f64 {
        meters / 1609.344
    }
}

fn format_distance<U: Unit>(meters: f64) -> String {
    format!("{:.2} {}", U::from_base(meters), U::SYMBOL)
}

fn main() {
    // T appears in no argument, so name it with ::<>.
    println!("{}", format_distance::<Kilometers>(5000.0));
    println!("{}", format_distance::<Miles>(5000.0));
}

// TRY IT: add a Feet unit.
