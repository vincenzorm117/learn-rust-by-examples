// 205: Safe functions around unsafe code
//
// The aim is to keep `unsafe` small and hide it behind a function that cannot
// be misused. The standard library is built this way. This version of
// `split_at_mut` needs `unsafe`, because the borrow checker cannot see that
// the two halves do not overlap.
//
// Run: ./run 205

fn split_in_two(items: &mut [i32], middle: usize) -> (&mut [i32], &mut [i32]) {
    let length = items.len();
    assert!(middle <= length); // this check makes the code below sound
    let start = items.as_mut_ptr();

    // SAFETY: both ranges lie within `items` and do not overlap.
    unsafe {
        (
            std::slice::from_raw_parts_mut(start, middle),
            std::slice::from_raw_parts_mut(start.add(middle), length - middle),
        )
    }
}

// fn naive(items: &mut [i32]) -> (&mut [i32], &mut [i32]) { (&mut items[..1], &mut items[1..]) } // ERROR E0499: borrowed as mutable twice

fn main() {
    let mut numbers = [1, 2, 3, 4];
    let (left, right) = split_in_two(&mut numbers, 2); // no unsafe here
    left[0] = 10;
    right[0] = 30;
    println!("{numbers:?}");
}

// TRY IT: call it with middle = 9 and confirm that it panics instead of
// corrupting memory.
