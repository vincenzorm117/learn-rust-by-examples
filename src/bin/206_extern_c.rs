// 206: Calling C functions
//
// An `extern "C"` block declares functions from a C library. The compiler
// cannot verify the declarations, so the block is `unsafe`. Functions that are
// harmless for every input can be marked `safe`. These two come from the C
// standard library.
//
// Run: ./run 206

use std::ffi::{CStr, CString, c_char, c_int};

unsafe extern "C" {
    safe fn abs(n: c_int) -> c_int;
    unsafe fn strlen(text: *const c_char) -> usize;
}

// The other direction: a function that C code could call.
extern "C" fn add(a: c_int, b: c_int) -> c_int {
    a + b
}

fn main() {
    println!("{}", abs(-5));

    // C strings end with a zero byte, which CString adds.
    let text = CString::new("hello").unwrap();
    // SAFETY: text is a valid, zero-terminated string.
    println!("{}", unsafe { strlen(text.as_ptr()) });

    let literal: &CStr = c"literal";
    println!("{}", literal.count_bytes());

    println!("{}", add(2, 3));
}

// TRY IT: declare and call toupper, which takes and returns a c_int.
