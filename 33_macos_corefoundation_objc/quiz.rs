// Quiz 33: CoreFoundation and Objective-C (lessons 267-271)
//
// Replace each todo!() with your own code, then run: ./quiz 33
// Check just one challenge, such as number 3: ./quiz 33 3
// Worked answers: quiz_answers.rs, next to this file
//
// This quiz needs macOS: on other systems it has no tests. Challenges 3 to 5
// use Cf, so do challenge 2 first, or they leak. Write a // SAFETY: comment
// next to every unsafe block.

#![cfg(target_os = "macos")]
#![allow(unused)]

use std::ffi::{CStr, c_char, c_void};

// Everything you need, declared for you, as in the lessons.
type CFTypeRef = *const c_void;
const UTF8: u32 = 0x0800_0100;
const NUMBER_I64: isize = 4;

#[repr(C)]
struct Callbacks {
    _private: [u8; 0],
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFTypeArrayCallBacks: Callbacks;
    static kCFTypeDictionaryKeyCallBacks: Callbacks;
    static kCFTypeDictionaryValueCallBacks: Callbacks;
    fn CFRetain(object: CFTypeRef) -> CFTypeRef;
    fn CFRelease(object: CFTypeRef);
    fn CFGetRetainCount(object: CFTypeRef) -> isize;
    fn CFStringCreateWithBytes(allocator: CFTypeRef, bytes: *const u8, length: isize, encoding: u32, external: bool) -> CFTypeRef;
    fn CFStringGetLength(string: CFTypeRef) -> isize;
    fn CFStringGetMaximumSizeForEncoding(length: isize, encoding: u32) -> isize;
    fn CFStringGetCString(string: CFTypeRef, buffer: *mut c_char, size: isize, encoding: u32) -> bool;
    fn CFNumberCreate(allocator: CFTypeRef, kind: isize, value: *const c_void) -> CFTypeRef;
    fn CFNumberGetValue(number: CFTypeRef, kind: isize, value: *mut c_void) -> bool;
    fn CFArrayCreate(allocator: CFTypeRef, values: *const CFTypeRef, count: isize, callbacks: *const Callbacks) -> CFTypeRef;
    fn CFArrayGetCount(array: CFTypeRef) -> isize;
    fn CFArrayGetValueAtIndex(array: CFTypeRef, index: isize) -> CFTypeRef;
    fn CFDictionaryCreate(allocator: CFTypeRef, keys: *const CFTypeRef, values: *const CFTypeRef, count: isize, key_callbacks: *const Callbacks, value_callbacks: *const Callbacks) -> CFTypeRef;
    fn CFDictionaryGetValue(dictionary: CFTypeRef, key: CFTypeRef) -> CFTypeRef;
}

type Id = *mut c_void;
type Sel = *const c_void;

#[link(name = "objc")]
unsafe extern "C" {
    fn objc_getClass(name: *const c_char) -> Id;
    fn sel_registerName(name: *const c_char) -> Sel;
    fn objc_msgSend();
    fn objc_autoreleasePoolPush() -> *mut c_void;
    fn objc_autoreleasePoolPop(pool: *mut c_void);
}

#[link(name = "Foundation", kind = "framework")]
unsafe extern "C" {}

// An owned CoreFoundation object, as in lesson 268.
struct Cf(CFTypeRef);

impl Cf {
    fn retain_count(&self) -> isize {
        // SAFETY: a Cf always holds a valid object.
        unsafe { CFGetRetainCount(self.0) }
    }
}

// 1. The length of a text in UTF-16 units, as CFStringGetLength counts it.
// Create a CFString, ask, and release it. (Lesson 267)
fn utf16_length(text: &str) -> isize {
    todo!()
}

// 2. Make Cf manage the retain count: a clone retains, and a drop releases.
// (Lesson 268)
impl Clone for Cf {
    fn clone(&self) -> Cf {
        todo!()
    }
}

impl Drop for Cf {
    fn drop(&mut self) {
        // Write your code here. (This one has no todo!(): a panic in drop
        // while a test is already failing would stop the whole quiz.)
    }
}

// 3. Convert text to a CFString and back. Texts of any length must work.
// (Lessons 267 and 268)
fn cf_string(text: &str) -> Cf {
    todo!()
}

fn rust_string(string: &Cf) -> String {
    todo!()
}

// 4. A CFArray of CFStrings, and the texts back out of one. (Lesson 269)
fn cf_array(items: &[&str]) -> Cf {
    todo!()
}

fn array_texts(array: &Cf) -> Vec<String> {
    todo!()
}

// 5. A CFDictionary from texts to numbers (as i64 CFNumbers), and a lookup
// in one. (Lesson 269)
fn cf_dictionary(pairs: &[(&str, i64)]) -> Cf {
    todo!()
}

fn lookup(dictionary: &Cf, key: &str) -> Option<i64> {
    todo!()
}

// 6. Turn text into capitals with NSString's uppercaseString, inside an
// autorelease pool of its own. (Lesson 270)
fn objc_uppercase(text: &str) -> String {
    todo!()
}

// 7. The number of processors, from [[NSProcessInfo processInfo]
// processorCount]. (Lesson 271)
fn processor_count() -> usize {
    todo!()
}

// 8. Split text with NSString's componentsSeparatedByString:, which answers
// an NSArray; read it with `count` (a usize) and `objectAtIndex:` (takes a
// usize). (Lessons 270 and 271)
fn split(text: &str, separator: &str) -> Vec<String> {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

// A CFString made without your answers. Long, so it is reference counted.
fn plain_string() -> Cf {
    let text = "a string that is long enough to be a real object";
    Cf(unsafe { CFStringCreateWithBytes(std::ptr::null(), text.as_ptr(), text.len() as isize, UTF8, false) })
}

#[test]
fn c01_utf16_length() {
    for text in ["", "hello", "Grüße", "世界", "👋🏽", "a😀b"] {
        assert_eq!(utf16_length(text), text.encode_utf16().count() as isize, "{text}");
    }
}

#[test]
fn c02_clone_and_drop() {
    let first = plain_string();
    let keep = unsafe { CFRetain(first.0) }; // lets the test look after drops
    assert_eq!(first.retain_count(), 2);
    let second = first.clone();
    assert_eq!(first.retain_count(), 3);
    assert_eq!(first.0, second.0);
    drop(second);
    assert_eq!(first.retain_count(), 2);
    drop(first);
    assert_eq!(unsafe { CFGetRetainCount(keep) }, 1);
    unsafe { CFRelease(keep) };
}

#[test]
fn c03_round_trip() {
    let long = "long text ".repeat(100);
    for text in ["", "plain", "Grüße, 世界 👋", long.as_str()] {
        assert_eq!(rust_string(&cf_string(text)), text);
    }
    assert_eq!(unsafe { CFStringGetLength(cf_string("four").0) }, 4);
}

#[test]
fn c04_arrays() {
    let array = cf_array(&["red", "green", "blue"]);
    assert_eq!(unsafe { CFArrayGetCount(array.0) }, 3);
    assert_eq!(array_texts(&array), ["red", "green", "blue"]);
    assert!(array_texts(&cf_array(&[])).is_empty());
    assert_eq!(array.retain_count(), 1, "the array should be owned once");
}

#[test]
fn c05_dictionaries() {
    let dictionary = cf_dictionary(&[("apples", 3), ("pears", -12), ("big", i64::MAX)]);
    assert_eq!(lookup(&dictionary, "apples"), Some(3));
    assert_eq!(lookup(&dictionary, "pears"), Some(-12));
    assert_eq!(lookup(&dictionary, "big"), Some(i64::MAX));
    assert_eq!(lookup(&dictionary, "plums"), None);
    assert_eq!(dictionary.retain_count(), 1);
}

#[test]
fn c06_objc_uppercase() {
    assert_eq!(objc_uppercase("hello"), "HELLO");
    assert_eq!(objc_uppercase("straße"), "STRASSE");
    assert_eq!(objc_uppercase(""), "");
}

#[test]
fn c07_processor_count() {
    let output = std::process::Command::new("sysctl").args(["-n", "hw.ncpu"]).output().unwrap();
    assert_eq!(processor_count().to_string(), String::from_utf8_lossy(&output.stdout).trim());
}

#[test]
fn c08_split() {
    assert_eq!(split("a,b,,c", ","), ["a", "b", "", "c"]);
    assert_eq!(split("one and two and three", " and "), ["one", "two", "three"]);
    assert_eq!(split("nothing", ","), ["nothing"]);
}
