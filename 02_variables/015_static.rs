// 015: Statics
//
// A `static` is one value at one fixed place in memory for the whole run of
// the program. A `const` is instead copied into each place that uses it. Use
// `const` by default, and `static` when there must be exactly one of
// something.
//
// Run: ./run 15

static GREETING: &str = "hello"; // &str is the type of text literals

fn main() {
    println!("{GREETING}");

    // Both prints show the same address: there is only one GREETING.
    // `&` takes the location of a value (lesson 051), {:p} prints it.
    println!("{}", format!("{:p}", &GREETING) == format!("{:p}", &GREETING));

    // GREETING = "bye"; // ERROR E0594: cannot assign to immutable static
}

// TRY IT: print the address itself with println!("{:p}", &GREETING); and run
// the program twice.
