// 203: unsafe and raw pointers
//
// Raw pointers (`*const T`, `*mut T`) may be null or dangling, and the borrow
// checker ignores them. Creating one is safe, but reading through one needs an
// `unsafe` block. There you promise to uphold rules that the compiler cannot
// check; everything else is still checked as usual.
//
// Run: ./run 203

fn main() {
    let mut n = 10;

    let p: *mut i32 = &raw mut n;
    println!("{}", p.is_null());

    // SAFETY: p points to n, which is alive and not borrowed elsewhere.
    unsafe {
        *p += 1;
        println!("{}", *p);
    }
    println!("{n}");

    // println!("{}", *p); // ERROR E0133: dereference of raw pointer is unsafe

    let nothing: *const i32 = std::ptr::null();
    println!("{}", nothing.is_null());
    // as_ref turns null into None, but still needs unsafe
    println!("{:?}", unsafe { nothing.as_ref() });
}

// TRY IT: with an array, read its second element through a pointer using
// p.add(1).
