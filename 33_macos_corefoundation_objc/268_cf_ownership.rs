// 268: Reference counting with Drop and Clone
//
// Every CoreFoundation object has a retain count. CFRetain adds one,
// CFRelease removes one, and the object is freed at zero. The naming rules
// say who owns what:
//
// - Create or Copy in the name: you own the result, and must release it.
// - Get in the name: you borrow it; retain it if you want to keep it.
//
// That is exactly Rust's ownership, done by hand. A wrapper whose Drop
// calls CFRelease and whose Clone calls CFRetain makes the compiler do it.
// It works like Rc (lesson 174), with the count kept inside the object.
//
// Run: ./run 268

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::c_void;

    type CFTypeRef = *const c_void;

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        unsafe fn CFStringCreateWithBytes(allocator: *const c_void, bytes: *const u8, length: isize, encoding: u32, external: bool) -> CFTypeRef;
        unsafe fn CFRetain(object: CFTypeRef) -> CFTypeRef;
        unsafe fn CFRelease(object: CFTypeRef);
        unsafe fn CFGetRetainCount(object: CFTypeRef) -> isize;
        unsafe fn CFStringGetLength(string: CFTypeRef) -> isize;
        unsafe fn CFEqual(a: CFTypeRef, b: CFTypeRef) -> bool;
    }

    /// An owned reference to a CoreFoundation object.
    pub struct Cf(CFTypeRef);

    impl Cf {
        /// Takes over an object we own (from a Create or Copy function).
        /// Answers None for null, which many functions return on failure.
        ///
        /// # Safety
        /// `object` must be null, or a CF object that we own.
        pub unsafe fn from_create(object: CFTypeRef) -> Option<Cf> {
            if object.is_null() { None } else { Some(Cf(object)) }
        }

        /// Keeps an object we only borrowed (from a Get function).
        ///
        /// # Safety
        /// `object` must be a valid CF object.
        pub unsafe fn from_get(object: CFTypeRef) -> Cf {
            // SAFETY: guaranteed by the caller.
            Cf(unsafe { CFRetain(object) })
        }

        pub fn retain_count(&self) -> isize {
            // SAFETY: self holds a valid object.
            unsafe { CFGetRetainCount(self.0) }
        }

        pub fn as_ptr(&self) -> CFTypeRef {
            self.0
        }
    }

    impl Clone for Cf {
        fn clone(&self) -> Cf {
            // SAFETY: self holds a valid object; the clone owns one count.
            Cf(unsafe { CFRetain(self.0) })
        }
    }

    impl Drop for Cf {
        fn drop(&mut self) {
            // SAFETY: we own one count, and give it back exactly once.
            unsafe { CFRelease(self.0) }
        }
    }

    impl PartialEq for Cf {
        fn eq(&self, other: &Cf) -> bool {
            // SAFETY: both hold valid objects.
            unsafe { CFEqual(self.0, other.0) }
        }
    }

    pub fn string(text: &str) -> Cf {
        // SAFETY: valid UTF-8 bytes; Create means we own the result.
        unsafe { Cf::from_create(CFStringCreateWithBytes(std::ptr::null(), text.as_ptr(), text.len() as isize, 0x0800_0100, false)) }
            .expect("out of memory")
    }

    pub fn main() {
        // Long, so that CoreFoundation does not store it in a special,
        // uncounted way, as it does for some short strings.
        let a = string("a string that is long enough to be a real object");
        println!("count after create: {}", a.retain_count());
        {
            let b = a.clone();
            println!("count with a clone: {}", a.retain_count());
            println!("same object: {}", a.as_ptr() == b.as_ptr());
        } // b is dropped: one CFRelease
        println!("count after the clone is gone: {}", a.retain_count());

        // SAFETY: a holds a valid object; this only reads it.
        println!("length: {}", unsafe { CFStringGetLength(a.as_ptr()) });
        println!("equal text: {}", a == string("a string that is long enough to be a real object"));
        // As if from a Get function.
        // SAFETY: a holds a valid object.
        let kept = unsafe { Cf::from_get(a.as_ptr()) };
        println!("count: {}", kept.retain_count());
    } // kept and a are released here: no leaks, no double frees
}

#[cfg(target_os = "macos")]
fn main() {
    mac::main();
}

#[cfg(not(target_os = "macos"))]
fn main() {
    println!("This lesson needs macOS.");
}

// TRY IT: add `impl std::fmt::Debug for Cf` using CFCopyDescription (a Copy
// function, so wrap its result in a Cf too).
