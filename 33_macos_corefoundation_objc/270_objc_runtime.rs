// 270: Calling Objective-C
//
// Most of macOS's frameworks (Foundation, AppKit) are written in
// Objective-C, whose method calls are really C calls into its runtime
// library: [object length] is objc_msgSend(object, sel("length")), where a
// "selector" is the method's interned name. objc_getClass finds a class by
// name, and classes are objects too, so class methods work the same way.
//
// objc_msgSend has no fixed signature: it is declared as taking nothing, and
// each call casts it to the real type of the method being called. Getting
// that type wrong is undefined behaviour, so check Apple's documentation.
// The objc2 crate generates all of these for you.
//
// Run: ./run 270

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CStr, c_char, c_void};

    type Id = *mut c_void; // any object
    type Sel = *const c_void; // a selector

    #[link(name = "objc")]
    unsafe extern "C" {
        unsafe fn objc_getClass(name: *const c_char) -> Id;
        unsafe fn sel_registerName(name: *const c_char) -> Sel;
        unsafe fn objc_msgSend();
        unsafe fn objc_autoreleasePoolPush() -> *mut c_void;
        unsafe fn objc_autoreleasePoolPop(pool: *mut c_void);
    }

    // Linking Foundation makes its classes, such as NSString, exist.
    #[link(name = "Foundation", kind = "framework")]
    unsafe extern "C" {}

    fn class(name: &CStr) -> Id {
        // SAFETY: name is a valid C string.
        let class = unsafe { objc_getClass(name.as_ptr()) };
        assert!(!class.is_null(), "no class {name:?}");
        class
    }

    fn sel(name: &CStr) -> Sel {
        // SAFETY: name is a valid C string.
        unsafe { sel_registerName(name.as_ptr()) }
    }

    pub fn main() {
        // Objects that methods return "autoreleased" are freed when the
        // innermost pool ends: Objective-C's way to hand back objects without
        // making the caller release them.
        // SAFETY: popped below, after every object from it is used.
        let pool = unsafe { objc_autoreleasePoolPush() };

        // Each method type, as a Rust function pointer type.
        type MakeFromUtf8 = unsafe extern "C" fn(Id, Sel, *const c_char) -> Id;
        type ReturnsObject = unsafe extern "C" fn(Id, Sel) -> Id;
        type ReturnsLength = unsafe extern "C" fn(Id, Sel) -> usize;
        type ReturnsText = unsafe extern "C" fn(Id, Sel) -> *const c_char;
        type TakesObject = unsafe extern "C" fn(Id, Sel, Id) -> Id;
        type TakesObjectReturnsBool = unsafe extern "C" fn(Id, Sel, Id) -> bool;

        // SAFETY: each transmute matches the documented type of the method
        // called through it, on objects of the right class.
        unsafe {
            let send = objc_msgSend as unsafe extern "C" fn();
            let make: MakeFromUtf8 = std::mem::transmute(send);
            let object: ReturnsObject = std::mem::transmute(send);
            let length: ReturnsLength = std::mem::transmute(send);
            let text: ReturnsText = std::mem::transmute(send);
            let with_object: TakesObject = std::mem::transmute(send);
            let with_object_bool: TakesObjectReturnsBool = std::mem::transmute(send);

            // NSString *greeting = [NSString stringWithUTF8String:"..."];
            let greeting = make(class(c"NSString"), sel(c"stringWithUTF8String:"), c"Hello from Rust, café ☕".as_ptr());
            println!("length: {}", length(greeting, sel(c"length"))); // UTF-16 units, like CFString

            let upper = object(greeting, sel(c"uppercaseString"));
            println!("upper: {}", CStr::from_ptr(text(upper, sel(c"UTF8String"))).to_string_lossy());

            let suffix = make(class(c"NSString"), sel(c"stringWithUTF8String:"), c" and Objective-C".as_ptr());
            let joined = with_object(greeting, sel(c"stringByAppendingString:"), suffix);
            println!("joined: {}", CStr::from_ptr(text(joined, sel(c"UTF8String"))).to_string_lossy());
            println!("has prefix: {}", with_object_bool(joined, sel(c"hasPrefix:"), greeting));

            // Every object can describe itself, and say what class it is.
            let class_name = object(object(joined, sel(c"class")), sel(c"description"));
            println!("class: {}", CStr::from_ptr(text(class_name, sel(c"UTF8String"))).to_string_lossy());

            objc_autoreleasePoolPop(pool);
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

// TRY IT: call [greeting componentsSeparatedByString:@" "] (an NSArray), and
// print its `count`.
