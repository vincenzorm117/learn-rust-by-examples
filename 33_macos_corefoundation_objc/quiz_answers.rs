// Worked answers for quiz 33: CoreFoundation and Objective-C
//
// There is often more than one good answer. If the tests pass, yours is fine.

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
    // SAFETY: valid UTF-8 bytes; we own the result, and release it once.
    unsafe {
        let string = CFStringCreateWithBytes(std::ptr::null(), text.as_ptr(), text.len() as isize, UTF8, false);
        let length = CFStringGetLength(string);
        CFRelease(string);
        length
    }
}

// 2. Make Cf manage the retain count: a clone retains, and a drop releases.
// (Lesson 268)
impl Clone for Cf {
    fn clone(&self) -> Cf {
        // SAFETY: self holds a valid object; the clone owns the new count.
        Cf(unsafe { CFRetain(self.0) })
    }
}

impl Drop for Cf {
    fn drop(&mut self) {
        // SAFETY: we own one count, and give it back once.
        unsafe { CFRelease(self.0) }
    }
}

// 3. Convert text to a CFString and back. Texts of any length must work.
// (Lessons 267 and 268)
fn cf_string(text: &str) -> Cf {
    // SAFETY: valid UTF-8 bytes; Create means we own the result.
    Cf(unsafe { CFStringCreateWithBytes(std::ptr::null(), text.as_ptr(), text.len() as isize, UTF8, false) })
}

fn rust_string(string: &Cf) -> String {
    // SAFETY: string holds a CFString; the buffer is as large as
    // CoreFoundation says it may need, plus the zero byte.
    unsafe {
        let size = CFStringGetMaximumSizeForEncoding(CFStringGetLength(string.0), UTF8) + 1;
        let mut buffer = vec![0 as c_char; size as usize];
        assert!(CFStringGetCString(string.0, buffer.as_mut_ptr(), size, UTF8));
        CStr::from_ptr(buffer.as_ptr()).to_string_lossy().into_owned()
    }
}

// 4. A CFArray of CFStrings, and the texts back out of one. (Lesson 269)
fn cf_array(items: &[&str]) -> Cf {
    // The Cf values release our counts when dropped; the array keeps its own.
    let strings: Vec<Cf> = items.iter().map(|item| cf_string(item)).collect();
    let pointers: Vec<CFTypeRef> = strings.iter().map(|string| string.0).collect();
    // SAFETY: the pointers are valid CF objects, and the callbacks are the
    // standard ones for CF objects.
    Cf(unsafe { CFArrayCreate(std::ptr::null(), pointers.as_ptr(), pointers.len() as isize, &kCFTypeArrayCallBacks) })
}

fn array_texts(array: &Cf) -> Vec<String> {
    // SAFETY: array holds a CFArray of CFStrings; values are borrowed (Get),
    // so retain them before wrapping them in a Cf.
    unsafe {
        (0..CFArrayGetCount(array.0))
            .map(|i| rust_string(&Cf(CFRetain(CFArrayGetValueAtIndex(array.0, i)))))
            .collect()
    }
}

// 5. A CFDictionary from texts to numbers (as i64 CFNumbers), and a lookup
// in one. (Lesson 269)
fn cf_dictionary(pairs: &[(&str, i64)]) -> Cf {
    let keys: Vec<Cf> = pairs.iter().map(|(key, _)| cf_string(key)).collect();
    // SAFETY: the value is an i64, as NUMBER_I64 says.
    let values: Vec<Cf> = pairs.iter().map(|(_, n)| Cf(unsafe { CFNumberCreate(std::ptr::null(), NUMBER_I64, (&raw const *n).cast()) })).collect();
    let key_pointers: Vec<CFTypeRef> = keys.iter().map(|key| key.0).collect();
    let value_pointers: Vec<CFTypeRef> = values.iter().map(|value| value.0).collect();
    // SAFETY: matching lists of valid CF objects, with the standard
    // callbacks.
    Cf(unsafe {
        CFDictionaryCreate(
            std::ptr::null(),
            key_pointers.as_ptr(),
            value_pointers.as_ptr(),
            pairs.len() as isize,
            &kCFTypeDictionaryKeyCallBacks,
            &kCFTypeDictionaryValueCallBacks,
        )
    })
}

fn lookup(dictionary: &Cf, key: &str) -> Option<i64> {
    let key = cf_string(key);
    // SAFETY: dictionary holds a CFDictionary of CFNumbers; the value is
    // borrowed, and read as the i64 it was made from.
    unsafe {
        let found = CFDictionaryGetValue(dictionary.0, key.0);
        if found.is_null() {
            return None;
        }
        let mut value: i64 = 0;
        CFNumberGetValue(found, NUMBER_I64, (&raw mut value).cast());
        Some(value)
    }
}

// From lesson 271: send a message with no arguments, for a method that
// returns R.
///
/// # Safety
/// The method must exist on `receiver`, take no arguments, and return R.
unsafe fn send<R>(receiver: Id, selector: &CStr) -> R {
    // SAFETY: guaranteed by the caller.
    unsafe {
        let function: unsafe extern "C" fn(Id, Sel) -> R = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
        function(receiver, sel_registerName(selector.as_ptr()))
    }
}

// 6. Turn text into capitals with NSString's uppercaseString, inside an
// autorelease pool of its own. (Lesson 270)
fn objc_uppercase(text: &str) -> String {
    let text = std::ffi::CString::new(text).unwrap();
    // SAFETY: each message matches the method's type; every object is used
    // inside the pool, and the result is copied before it ends.
    unsafe {
        let pool = objc_autoreleasePoolPush();
        let make: unsafe extern "C" fn(Id, Sel, *const c_char) -> Id = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
        let string = make(objc_getClass(c"NSString".as_ptr()), sel_registerName(c"stringWithUTF8String:".as_ptr()), text.as_ptr());
        let upper: Id = send(string, c"uppercaseString");
        let result = CStr::from_ptr(send::<*const c_char>(upper, c"UTF8String")).to_string_lossy().into_owned();
        objc_autoreleasePoolPop(pool);
        result
    }
}

// 7. The number of processors, from [[NSProcessInfo processInfo]
// processorCount]. (Lesson 271)
fn processor_count() -> usize {
    // SAFETY: processInfo and processorCount take no arguments, and answer
    // an object and an NSUInteger.
    unsafe {
        let info: Id = send(objc_getClass(c"NSProcessInfo".as_ptr()), c"processInfo");
        send(info, c"processorCount")
    }
}

// 8. Split text with NSString's componentsSeparatedByString:, which answers
// an NSArray; read it with `count` (a usize) and `objectAtIndex:` (takes a
// usize). (Lessons 270 and 271)
fn split(text: &str, separator: &str) -> Vec<String> {
    let (text, separator) = (std::ffi::CString::new(text).unwrap(), std::ffi::CString::new(separator).unwrap());
    // SAFETY: each message matches the method's type; everything is used
    // inside the pool.
    unsafe {
        let pool = objc_autoreleasePoolPush();
        let send_any = objc_msgSend as unsafe extern "C" fn();
        let make: unsafe extern "C" fn(Id, Sel, *const c_char) -> Id = std::mem::transmute(send_any);
        let with_object: unsafe extern "C" fn(Id, Sel, Id) -> Id = std::mem::transmute(send_any);
        let at_index: unsafe extern "C" fn(Id, Sel, usize) -> Id = std::mem::transmute(send_any);

        let class = objc_getClass(c"NSString".as_ptr());
        let from_utf8 = sel_registerName(c"stringWithUTF8String:".as_ptr());
        let string = make(class, from_utf8, text.as_ptr());
        let separator = make(class, from_utf8, separator.as_ptr());
        let parts = with_object(string, sel_registerName(c"componentsSeparatedByString:".as_ptr()), separator);

        let count: usize = send(parts, c"count");
        let words = (0..count)
            .map(|i| {
                let part = at_index(parts, sel_registerName(c"objectAtIndex:".as_ptr()), i);
                CStr::from_ptr(send::<*const c_char>(part, c"UTF8String")).to_string_lossy().into_owned()
            })
            .collect();
        objc_autoreleasePoolPop(pool);
        words
    }
}
