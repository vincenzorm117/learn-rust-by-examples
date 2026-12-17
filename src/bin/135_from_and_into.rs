// 135: From and Into
//
// `From` describes a conversion that always works. Implementing `From` gives
// you the reverse spelling, `.into()`, for free. With `into` the target type
// must be clear from the context.
//
// Run: ./run 135

struct Celsius(f64);
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

fn main() {
    println!("{}", Fahrenheit::from(Celsius(100.0)).0);

    let f: Fahrenheit = Celsius(0.0).into();
    println!("{}", f.0);

    // The standard library uses these everywhere.
    let s: String = "text".into();
    let wide = i64::from(5_i32); // lossless, so it can never fail
    println!("{s} {wide}");
    // let narrow = i32::from(5_i64); // ERROR E0277: i32 cannot be made from i64
}

// TRY IT: write a function taking `impl Into<String>` and call it with a &str
// and with a String.
