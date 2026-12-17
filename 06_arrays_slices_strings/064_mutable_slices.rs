// 064: Changing data through a slice
//
// A `&mut [T]` can modify the elements but cannot change how many there are.
// Many useful methods, such as `sort` and `swap`, work on mutable slices.
//
// Run: ./run 64

fn main() {
    let mut numbers = [5, 3, 8, 1, 9];

    numbers[1..4].sort(); // sorts only the middle part
    println!("{numbers:?}");

    clear_first(&mut numbers);
    println!("{numbers:?}");

    // Two mutable slices at once are fine if they do not overlap.
    let (left, right) = numbers.split_at_mut(2);
    left[0] = right[0];
    println!("{numbers:?}");
}

fn clear_first(values: &mut [i32]) {
    values[0] = 0;
}

// TRY IT: reverse just the last three elements with the reverse() method.
