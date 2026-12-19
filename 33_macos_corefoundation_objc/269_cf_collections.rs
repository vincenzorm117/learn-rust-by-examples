// 269: CFArray, CFDictionary and CFNumber
//
// CoreFoundation's collections hold any CF objects. When you create one, you
// pass "callbacks" that say how to retain and release its elements: for CF
// objects, the ready-made kCFTypeArrayCallBacks and friends. Those are C
// global variables, which Rust declares as `static` inside extern blocks.
//
// Real data comes back the same way: CFLocaleCopyCurrent describes this
// computer's language and region settings.
//
// Run: ./run 269

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CStr, c_char, c_void};

    type CFTypeRef = *const c_void;

    // The callback structs' fields do not matter here: we only pass their
    // addresses on.
    #[repr(C)]
    pub struct Callbacks {
        _private: [u8; 0],
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        static kCFTypeArrayCallBacks: Callbacks;
        static kCFTypeDictionaryKeyCallBacks: Callbacks;
        static kCFTypeDictionaryValueCallBacks: Callbacks;

        unsafe fn CFStringCreateWithBytes(allocator: CFTypeRef, bytes: *const u8, length: isize, encoding: u32, external: bool) -> CFTypeRef;
        unsafe fn CFStringGetCStringPtr(string: CFTypeRef, encoding: u32) -> *const c_char;
        unsafe fn CFStringGetCString(string: CFTypeRef, buffer: *mut c_char, size: isize, encoding: u32) -> bool;
        unsafe fn CFNumberCreate(allocator: CFTypeRef, kind: isize, value: *const c_void) -> CFTypeRef;
        unsafe fn CFNumberGetValue(number: CFTypeRef, kind: isize, value: *mut c_void) -> bool;
        unsafe fn CFArrayCreate(allocator: CFTypeRef, values: *const CFTypeRef, count: isize, callbacks: *const Callbacks) -> CFTypeRef;
        unsafe fn CFArrayGetCount(array: CFTypeRef) -> isize;
        unsafe fn CFArrayGetValueAtIndex(array: CFTypeRef, index: isize) -> CFTypeRef;
        unsafe fn CFDictionaryCreate(allocator: CFTypeRef, keys: *const CFTypeRef, values: *const CFTypeRef, count: isize, key_callbacks: *const Callbacks, value_callbacks: *const Callbacks) -> CFTypeRef;
        unsafe fn CFDictionaryGetValue(dictionary: CFTypeRef, key: CFTypeRef) -> CFTypeRef;
        unsafe fn CFLocaleCopyCurrent() -> CFTypeRef;
        unsafe fn CFLocaleGetIdentifier(locale: CFTypeRef) -> CFTypeRef;
        unsafe fn CFRelease(object: CFTypeRef);
    }

    const UTF8: u32 = 0x0800_0100;
    const NUMBER_I64: isize = 4; // kCFNumberSInt64Type

    // These small helpers create objects that the caller must release.
    fn string(text: &str) -> CFTypeRef {
        // SAFETY: valid UTF-8 bytes for their length.
        unsafe { CFStringCreateWithBytes(std::ptr::null(), text.as_ptr(), text.len() as isize, UTF8, false) }
    }

    fn number(n: i64) -> CFTypeRef {
        // SAFETY: the value is an i64, as the kind says.
        unsafe { CFNumberCreate(std::ptr::null(), NUMBER_I64, (&raw const n).cast()) }
    }

    /// # Safety
    /// `string` must be a valid CFString.
    unsafe fn text(string: CFTypeRef) -> String {
        // SAFETY: guaranteed by the caller. GetCStringPtr is fast but may
        // answer null; then copy into a buffer.
        unsafe {
            let direct = CFStringGetCStringPtr(string, UTF8);
            if !direct.is_null() {
                return CStr::from_ptr(direct).to_string_lossy().into_owned();
            }
            let mut buffer = [0 as c_char; 256];
            assert!(CFStringGetCString(string, buffer.as_mut_ptr(), buffer.len() as isize, UTF8));
            CStr::from_ptr(buffer.as_ptr()).to_string_lossy().into_owned()
        }
    }

    pub fn main() {
        // SAFETY: every object below is valid, released once when we are done
        // with it, and read with the type it has.
        unsafe {
            let words = [string("red"), string("green"), string("blue")];
            let array = CFArrayCreate(std::ptr::null(), words.as_ptr(), 3, &kCFTypeArrayCallBacks);
            for word in words {
                CFRelease(word); // the array retained its own counts
            }
            let all: Vec<String> = (0..CFArrayGetCount(array)).map(|i| text(CFArrayGetValueAtIndex(array, i))).collect();
            println!("array: {all:?}");

            let keys = [string("apples"), string("pears")];
            let values = [number(3), number(12)];
            let dictionary = CFDictionaryCreate(std::ptr::null(), keys.as_ptr(), values.as_ptr(), 2, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
            for object in keys.into_iter().chain(values) {
                CFRelease(object);
            }

            for name in ["pears", "plums"] {
                let key = string(name);
                // A Get function: the value is borrowed from the dictionary.
                let found = CFDictionaryGetValue(dictionary, key);
                if found.is_null() {
                    println!("{name}: missing");
                } else {
                    let mut value: i64 = 0;
                    CFNumberGetValue(found, NUMBER_I64, (&raw mut value).cast());
                    println!("{name}: {value}");
                }
                CFRelease(key);
            }

            let locale = CFLocaleCopyCurrent(); // Copy: ours to release
            println!("locale: {}", text(CFLocaleGetIdentifier(locale))); // Get: borrowed
            CFRelease(locale);

            CFRelease(dictionary);
            CFRelease(array);
        }
    }
}

#[cfg(target_os = "macos")]
fn main() {
    mac::main();
}

#[cfg(not(target_os = "macos"))]
fn main() {
    println!("This lesson needs macOS.");
}

// TRY IT: rewrite this lesson with the Cf wrapper from lesson 268, so that
// none of the CFRelease calls are needed.
