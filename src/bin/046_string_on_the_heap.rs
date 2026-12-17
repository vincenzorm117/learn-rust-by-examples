// 046: What a String is made of
//
// A `String` variable is small and fixed in size: a pointer, a length and a
// capacity. The text itself lives elsewhere, on the heap, so it can grow. This
// split is what makes ownership matter.
//
// Run: ./run 46

fn main() {
    let mut s = String::from("hi");
    println!("variable itself: {} bytes", size_of::<String>());
    println!("length {}, capacity {}", s.len(), s.capacity());

    s.push_str(", this text is now longer");
    println!("length {}, capacity {}", s.len(), s.capacity());
    println!("variable itself: {} bytes", size_of::<String>());
    println!("{s}");
}

// TRY IT: start from String::with_capacity(100) and watch the capacity as you
// push text.
