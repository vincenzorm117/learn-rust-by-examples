// The program of the demo workspace. Run it from the repository folder with
// cargo run --manifest-path 24_cargo_and_tooling/demo/Cargo.toml -p app

// The code that build.rs wrote into OUT_DIR.
include!(concat!(env!("OUT_DIR"), "/generated.rs"));

// The C function that build.rs compiled and linked.
unsafe extern "C" {
    safe fn answer() -> i32;
}

fn main() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    println!("rectangle(3, 4) = {}", shapes::rectangle(3, 4));
    println!("square(5) = {}", shapes::square(5));
    println!("answer() from C = {}", answer());
    println!("built with the {BUILT_WITH_PROFILE} profile");

    #[cfg(feature = "words")]
    println!("{}", shapes::describe(shapes::square(5)));
    #[cfg(not(feature = "words"))]
    println!("(the words feature is off)");
}
