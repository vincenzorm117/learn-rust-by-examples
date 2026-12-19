// 267: CoreFoundation: CFString
//
// CoreFoundation is the C layer beneath much of macOS: preferences, URLs,
// dates, property lists. Its objects are reached through "refs", pointers
// to opaque types such as CFStringRef, and they are reference counted: you
// own an object you got from a function with Create or Copy in its name, and
// must give it back with CFRelease (lesson 268 automates this).
//
// Text is the first hurdle: CFString stores UTF-16, while Rust uses UTF-8.
// You convert by passing bytes in and getting bytes out, with the encoding
// named each time.
//
// Run: ./run 267

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CStr, c_char, c_void};

    type CFStringRef = *const c_void;
    type CFIndex = isize;
    type CFStringEncoding = u32;
    const UTF8: CFStringEncoding = 0x0800_0100; // kCFStringEncodingUTF8

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        unsafe fn CFStringCreateWithBytes(allocator: *const c_void, bytes: *const u8, length: CFIndex, encoding: CFStringEncoding, external: bool) -> CFStringRef;
        unsafe fn CFStringGetLength(string: CFStringRef) -> CFIndex;
        unsafe fn CFStringGetMaximumSizeForEncoding(length: CFIndex, encoding: CFStringEncoding) -> CFIndex;
        unsafe fn CFStringGetCString(string: CFStringRef, buffer: *mut c_char, size: CFIndex, encoding: CFStringEncoding) -> bool;
        unsafe fn CFStringCreateMutableCopy(allocator: *const c_void, max_length: CFIndex, string: CFStringRef) -> CFStringRef;
        unsafe fn CFStringUppercase(string: CFStringRef, locale: *const c_void);
        unsafe fn CFShow(object: *const c_void);
        unsafe fn CFRelease(object: *const c_void);
    }

    fn to_cf(text: &str) -> CFStringRef {
        // SAFETY: the bytes are valid UTF-8 for their length; a null
        // allocator means "the default one".
        unsafe { CFStringCreateWithBytes(std::ptr::null(), text.as_ptr(), text.len() as CFIndex, UTF8, false) }
    }

    /// # Safety
    /// `string` must be a valid CFStringRef.
    unsafe fn to_rust(string: CFStringRef) -> String {
        // SAFETY: guaranteed by the caller; the buffer is as big as
        // CoreFoundation says it may need, plus the zero byte.
        unsafe {
            let size = CFStringGetMaximumSizeForEncoding(CFStringGetLength(string), UTF8) + 1;
            let mut buffer = vec![0 as c_char; size as usize];
            assert!(CFStringGetCString(string, buffer.as_mut_ptr(), size, UTF8));
            CStr::from_ptr(buffer.as_ptr()).to_string_lossy().into_owned()
        }
    }

    pub fn main() {
        let text = "Grüße, 世界 👋";
        let string = to_cf(text);

        // SAFETY: string is a valid CFString we own, released at the end.
        unsafe {
            CFShow(string); // a debugging aid: prints to stderr, escaping non-ASCII
            println!("Rust: {} bytes, {} chars", text.len(), text.chars().count());
            // The emoji is two UTF-16 units, the others one each.
            println!("CFString: {} UTF-16 units", CFStringGetLength(string));
            println!("back to Rust: {}", to_rust(string));

            let upper = CFStringCreateMutableCopy(std::ptr::null(), 0, string);
            CFStringUppercase(upper, std::ptr::null()); // ß becomes SS
            println!("uppercase: {}", to_rust(upper));

            CFRelease(upper);
            CFRelease(string);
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

// TRY IT: use CFStringFind or CFStringHasPrefix (look them up in Apple's
// documentation) on a CFString of your own.
