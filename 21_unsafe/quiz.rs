// Quiz 21: Unsafe Rust (lessons 203-207)
//
// Replace each todo!() with your own code, then run: ./quiz 21
// Check just one challenge, such as number 3: ./quiz 21 3
// Worked answers: quiz_answers.rs, next to this file
//
// Write a // SAFETY: comment next to every unsafe block, saying why it is
// allowed. The tests cannot check that, or every possible mistake with
// pointers, so work carefully.

#![allow(unused)]

// 1. Swap the two numbers through raw pointers. (Lesson 203)
/// # Safety
/// Both pointers must be valid for reading and writing.
unsafe fn swap_raw(a: *mut i32, b: *mut i32) {
    todo!()
}

// 2. Add up `length` numbers that start at `start`. Answer with 0 if the
// pointer is null. (Lesson 204)
/// # Safety
/// `start` must be null, or point to at least `length` numbers in a row.
unsafe fn sum_raw(start: *const i32, length: usize) -> i32 {
    todo!()
}

// 3. Answer with mutable references to two different elements at the same
// time. Give None if the positions are equal or out of bounds, since only then
// would this be wrong. (Lesson 205)
fn two_mut(items: &mut [i32], i: usize, j: usize) -> Option<(&mut i32, &mut i32)> {
    todo!()
}

// 4. View a slice of u32 values as the bytes they consist of, without copying.
// std::slice::from_raw_parts and pointer.cast() will help. (Lesson 205)
fn as_bytes(numbers: &[u32]) -> &[u8] {
    todo!()
}

// 5. Declare the C function `strlen`, and wrap it in a safe function. Answer
// None if the text contains a zero byte, because then it cannot become a C
// string. (Lesson 206)
use std::ffi::{CString, c_char};

// declare strlen here

fn c_length(text: &str) -> Option<usize> {
    todo!()
}

// 6. Hand out the numbers 1, 2, 3 and so on, also when several threads ask at
// once. Do it without `unsafe`, using a suitable static. (Lesson 207)
use std::sync::atomic::{AtomicU32, Ordering};

// write the static here

fn next_id() -> u32 {
    todo!()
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
        todo!()
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        todo!()
    }
}

impl<T> Drop for MyBox<T> {
    fn drop(&mut self) {
        todo!()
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
        todo!()
    }

    fn pop(&mut self) -> Option<i32> {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_swap_raw() {
    let (mut x, mut y) = (1, 2);
    unsafe { swap_raw(&raw mut x, &raw mut y) };
    assert_eq!((x, y), (2, 1));
}

#[test]
fn c02_sum_raw() {
    let numbers = [1, 2, 3, 4];
    assert_eq!(unsafe { sum_raw(numbers.as_ptr(), 3) }, 6);
    assert_eq!(unsafe { sum_raw(numbers.as_ptr(), 0) }, 0);
    assert_eq!(unsafe { sum_raw(std::ptr::null(), 5) }, 0);
}

#[test]
fn c03_two_mut() {
    let mut items = [1, 2, 3];
    let (a, b) = two_mut(&mut items, 2, 0).unwrap();
    std::mem::swap(a, b);
    assert_eq!(items, [3, 2, 1]);
    assert!(two_mut(&mut items, 1, 1).is_none());
    assert!(two_mut(&mut items, 0, 3).is_none());
}

#[test]
fn c04_as_bytes() {
    let numbers = [1_u32, u32::MAX];
    let bytes = as_bytes(&numbers);
    assert_eq!(bytes.len(), 8);
    assert_eq!(bytes[..4], 1_u32.to_ne_bytes());
    assert_eq!(bytes[4..], [255; 4]);
    assert!(as_bytes(&[]).is_empty());
}

#[test]
fn c05_strlen() {
    assert_eq!(c_length("hello"), Some(5));
    assert_eq!(c_length(""), Some(0));
    assert_eq!(c_length("a\0b"), None);
}

#[test]
fn c06_next_id() {
    let mut ids: Vec<u32> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..4)
            .map(|_| s.spawn(|| (0..100).map(|_| next_id()).collect::<Vec<_>>()))
            .collect();
        handles.into_iter().flat_map(|handle| handle.join().unwrap()).collect()
    });
    ids.sort();
    assert_eq!(ids, (1..=400).collect::<Vec<u32>>());
}

#[test]
fn c07_my_box() {
    let counter = std::rc::Rc::new(5);
    let boxed = MyBox::new(std::rc::Rc::clone(&counter));
    assert_eq!(**boxed, 5);
    assert_eq!(std::rc::Rc::strong_count(&counter), 2);
    drop(boxed);
    assert_eq!(std::rc::Rc::strong_count(&counter), 1);
}

#[test]
fn c08_small_stack() {
    let mut stack = SmallStack::new();
    assert_eq!(stack.pop(), None);
    for n in 1..=4 {
        assert!(stack.push(n));
    }
    assert!(!stack.push(5));
    assert_eq!((stack.pop(), stack.pop()), (Some(4), Some(3)));
    assert!(stack.push(9));
    assert_eq!((stack.pop(), stack.pop(), stack.pop(), stack.pop()), (Some(9), Some(2), Some(1), None));
}
