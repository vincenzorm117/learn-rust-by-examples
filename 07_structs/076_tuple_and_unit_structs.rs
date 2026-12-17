// 076: Tuple structs and unit structs
//
// A tuple struct has a name but unnamed fields. It is a cheap way to give a
// plain value its own type, so that two kinds of number cannot be confused. A
// unit struct has no fields at all.
//
// Run: ./run 76

struct Meters(f64);
struct Seconds(f64);
struct Marker; // no data; becomes useful with traits (lesson 126)

fn main() {
    let distance = Meters(100.0);
    let time = Seconds(9.58);
    println!("{:.2} m/s", speed(distance, time));

    // speed(Seconds(1.0), Meters(1.0)); // ERROR E0308: arguments are swapped

    let _marker = Marker;
    println!("{} bytes", size_of::<Marker>());
}

fn speed(distance: Meters, time: Seconds) -> f64 {
    distance.0 / time.0
}

// TRY IT: add a `Kilometers` struct and a function that converts it to
// `Meters`.
