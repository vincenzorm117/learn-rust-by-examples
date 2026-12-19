// 271: Foundation: asking macOS about itself
//
// With objc_msgSend from lesson 270, any Foundation class is in reach.
// NSProcessInfo describes the running program and the computer, and
// NSFileManager knows the user's standard folders.
//
// Many Foundation and CoreFoundation types are "toll-free bridged": an
// NSString is a CFString in memory, so a CF function can be called on it
// directly. The two halves of this section meet here.
//
// Run: ./run 271

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CStr, c_char, c_void};

    type Id = *mut c_void;
    type Sel = *const c_void;

    #[link(name = "objc")]
    unsafe extern "C" {
        unsafe fn objc_getClass(name: *const c_char) -> Id;
        unsafe fn sel_registerName(name: *const c_char) -> Sel;
        unsafe fn objc_msgSend();
        unsafe fn objc_autoreleasePoolPush() -> *mut c_void;
        unsafe fn objc_autoreleasePoolPop(pool: *mut c_void);
    }

    #[link(name = "Foundation", kind = "framework")]
    unsafe extern "C" {
        unsafe fn CFStringGetLength(string: *const c_void) -> isize;
    }

    fn sel(name: &CStr) -> Sel {
        // SAFETY: name is a valid C string.
        unsafe { sel_registerName(name.as_ptr()) }
    }

    /// Sends a message with no arguments, for a method that returns `R`.
    ///
    /// # Safety
    /// The method must exist on `receiver`, take no arguments, and return
    /// `R` (or something with the same layout).
    unsafe fn send<R>(receiver: Id, selector: &CStr) -> R {
        // SAFETY: guaranteed by the caller.
        unsafe {
            let function: unsafe extern "C" fn(Id, Sel) -> R = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            function(receiver, sel(selector))
        }
    }

    /// # Safety
    /// `string` must be an NSString.
    unsafe fn rust_string(string: Id) -> String {
        // SAFETY: guaranteed by the caller; UTF8String lives as long as the
        // autorelease pool, and is copied at once.
        unsafe { CStr::from_ptr(send::<*const c_char>(string, c"UTF8String")).to_string_lossy().into_owned() }
    }

    pub fn main() {
        // SAFETY: every message below matches the method's documented type;
        // the objects are used only inside the pool.
        unsafe {
            let pool = objc_autoreleasePoolPush();

            let info: Id = send(objc_getClass(c"NSProcessInfo".as_ptr()), c"processInfo");
            println!("OS: {}", rust_string(send(info, c"operatingSystemVersionString")));
            println!("processors: {} ({} active)", send::<usize>(info, c"processorCount"), send::<usize>(info, c"activeProcessorCount"));
            println!("memory: {} GB", send::<u64>(info, c"physicalMemory") >> 30);
            println!("up for {:.0} hours", send::<f64>(info, c"systemUptime") / 3600.0);
            println!("process: {} ({})", rust_string(send(info, c"processName")), send::<i32>(info, c"processIdentifier"));
            println!("low power mode: {}", send::<bool>(info, c"isLowPowerModeEnabled"));

            let manager: Id = send(objc_getClass(c"NSFileManager".as_ptr()), c"defaultManager");
            let home: Id = send(manager, c"homeDirectoryForCurrentUser"); // an NSURL
            let path: Id = send(home, c"path"); // an NSString
            println!("home folder: {}", rust_string(path));

            // Toll-free bridging: a CF function, called on an NSString.
            println!("path length via CoreFoundation: {}", CFStringGetLength(path));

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

// TRY IT: print [[NSProcessInfo processInfo] thermalState], an integer from
// 0 (nominal) to 3 (critical), and [NSProcessInfo hostName].
