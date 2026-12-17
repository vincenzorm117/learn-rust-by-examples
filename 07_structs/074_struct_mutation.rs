// 074: Changing struct fields
//
// Mutability belongs to the variable, not to individual fields: either the
// whole struct can change or none of it can.
//
// Run: ./run 74

struct Counter {
    label: String,
    count: u32,
}

fn main() {
    let mut clicks = Counter { label: String::from("clicks"), count: 0 };
    clicks.count += 1;
    clicks.label.push_str(" today");
    println!("{}: {}", clicks.label, clicks.count);

    let frozen = Counter { label: String::from("frozen"), count: 5 };
    // frozen.count = 6; // ERROR E0594: cannot assign, `frozen` is not declared as mutable
    println!("{}: {}", frozen.label, frozen.count);
}

// TRY IT: write a function that takes &mut Counter and resets its count to
// zero.
