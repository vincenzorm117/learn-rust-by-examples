// 175: Cell: changing through a shared reference
//
// Normally a `&` reference means read-only. `Cell` is an exception for small
// values: `get` copies the value out and `set` replaces it. That is safe
// because no reference to the inside is ever handed out. This is called
// interior mutability.
//
// Run: ./run 175

use std::cell::Cell;

struct Sensor {
    reading: i32,
    times_read: Cell<u32>,
}

impl Sensor {
    fn read(&self) -> i32 {
        // &self, yet the counter can change
        self.times_read.set(self.times_read.get() + 1);
        self.reading
    }
}

fn main() {
    let sensor = Sensor { reading: 21, times_read: Cell::new(0) }; // not mut
    sensor.read();
    println!("{}", sensor.read());
    println!("read {} times", sensor.times_read.get());
}

// TRY IT: use Cell's replace method to set a new value and print the old one.
