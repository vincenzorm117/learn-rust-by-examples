// Worked answers for quiz 21: Unsafe Rust
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Swap the two numbers through raw pointers. (Lesson 203)
/// # Safety
/// Both pointers must be valid for reading and writing.
unsafe fn swap_raw(a: *mut i32, b: *mut i32) {
    // SAFETY: the caller guarantees that both pointers are valid.
    unsafe {
        let old_a = *a;
        *a = *b;
        *b = old_a;
    }
}

// 2. Add up `length` numbers that start at `start`. Answer with 0 if the
// pointer is null. (Lesson 204)
/// # Safety
/// `start` must be null, or point to at least `length` numbers in a row.
unsafe fn sum_raw(start: *const i32, length: usize) -> i32 {
    if start.is_null() {
        return 0;
    }
    let mut sum = 0;
    for i in 0..length {
        // SAFETY: the caller guarantees that there are `length` numbers.
        sum += unsafe { *start.add(i) };
    }
    sum
}

// 3. Answer with mutable references to two different elements at the same
// time. Give None if the positions are equal or out of bounds, since only then
// would this be wrong. (Lesson 205)
fn two_mut(items: &mut [i32], i: usize, j: usize) -> Option<(&mut i32, &mut i32)> {
    if i == j || i >= items.len() || j >= items.len() {
        return None;
    }
    let start = items.as_mut_ptr();
    // SAFETY: both positions are in bounds, and they are different, so the
    // two references never point to the same element.
    unsafe { Some((&mut *start.add(i), &mut *start.add(j))) }
}

// 4. View a slice of u32 values as the bytes they consist of, without copying.
// std::slice::from_raw_parts and pointer.cast() will help. (Lesson 205)
fn as_bytes(numbers: &[u32]) -> &[u8] {
    let start: *const u8 = numbers.as_ptr().cast();
    // SAFETY: the bytes belong to `numbers`, every u32 has 4 of them, and any
    // byte is a valid u8. The result borrows from `numbers`.
    unsafe { std::slice::from_raw_parts(start, numbers.len() * 4) }
}

// 5. Declare the C function `strlen`, and wrap it in a safe function. Answer
// None if the text contains a zero byte, because then it cannot become a C
// string. (Lesson 206)
use std::ffi::{CString, c_char};

unsafe extern "C" {
    unsafe fn strlen(text: *const c_char) -> usize;
}

fn c_length(text: &str) -> Option<usize> {
    let text = CString::new(text).ok()?;
    // SAFETY: a CString is valid and ends with a zero byte.
    Some(unsafe { strlen(text.as_ptr()) })
}

// 6. Hand out the numbers 1, 2, 3 and so on, also when several threads ask at
// once. Do it without `unsafe`, using a suitable static. (Lesson 207)
use std::sync::atomic::{AtomicU32, Ordering};

static LAST_ID: AtomicU32 = AtomicU32::new(0);

fn next_id() -> u32 {
    LAST_ID.fetch_add(1, Ordering::Relaxed) + 1
}

// 7. Build your own Box. Box::into_raw turns a Box into a raw pointer and
// gives up ownership, and Box::from_raw does the reverse. Nothing may leak,
// and nothing may be freed twice. (Lesson 205)
use std::ops::Deref;

struct MyBox<T> {
    pointer: *mut T,
}

impl<T> MyBox<T> {
    fn new(value: T) -> Self {
        MyBox { pointer: Box::into_raw(Box::new(value)) }
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: the pointer stays valid until drop.
        unsafe { &*self.pointer }
    }
}

impl<T> Drop for MyBox<T> {
    fn drop(&mut self) {
        // SAFETY: the pointer came from Box::into_raw, and drop runs only once.
        drop(unsafe { Box::from_raw(self.pointer) });
    }
}

// 8. A stack with room for 4 numbers and no heap memory. The slots start out
// uninitialised: MaybeUninit, which is new, stands for memory that may not
// hold a value yet. slot.write(n) fills a slot, and unsafe {
// slot.assume_init() } reads one that you know is filled. `push` answers false
// when the stack is full. (Lesson 205)
use std::mem::MaybeUninit;

struct SmallStack {
    slots: [MaybeUninit<i32>; 4],
    length: usize, // the first `length` slots are filled
}

impl SmallStack {
    fn new() -> Self {
        SmallStack { slots: [MaybeUninit::uninit(); 4], length: 0 }
    }

    fn push(&mut self, n: i32) -> bool {
        if self.length == self.slots.len() {
            return false;
        }
        self.slots[self.length].write(n);
        self.length += 1;
        true
    }

    fn pop(&mut self) -> Option<i32> {
        if self.length == 0 {
            return None;
        }
        self.length -= 1;
        // SAFETY: every slot below the old length has been written.
        Some(unsafe { self.slots[self.length].assume_init() })
    }
}
