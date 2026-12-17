// 075: Field shorthand and update syntax
//
// When a variable has the same name as a field, write it once. `..other` fills
// the remaining fields from another value; fields that are not `Copy` are
// moved out of it.
//
// Run: ./run 75

struct Settings {
    volume: u8,
    muted: bool,
    speed: f64,
}

fn main() {
    let volume = 7;
    let base = Settings { volume, muted: false, speed: 1.0 };

    let quiet = Settings { muted: true, ..base };

    println!("{} {} {}", base.volume, base.muted, base.speed);
    println!("{} {} {}", quiet.volume, quiet.muted, quiet.speed);
}

// TRY IT: add a String field `name`. Which line stops compiling, and how can
// clone() fix it?
