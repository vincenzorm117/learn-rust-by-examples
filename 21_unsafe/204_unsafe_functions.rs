// 204: unsafe functions
//
// An `unsafe fn` has requirements that its caller must meet. Document them
// under "Safety". Calling it needs an `unsafe` block, and so do unsafe
// operations within its own body.
//
// Run: ./run 204

/// Returns the element at `index` without checking the bounds.
///
/// # Safety
/// `index` must be less than `items.len()`.
unsafe fn get_fast(items: &[i32], index: usize) -> i32 {
    // SAFETY: the caller guarantees that index is in bounds.
    unsafe { *items.as_ptr().add(index) }
}

fn main() {
    let items = [10, 20, 30];

    // SAFETY: 2 is less than 3.
    println!("{}", unsafe { get_fast(&items, 2) });

    // get_fast(&items, 2); // ERROR E0133: call to unsafe function
}

// TRY IT: add debug_assert!(index < items.len()) to the function. In which
// builds does it run?
