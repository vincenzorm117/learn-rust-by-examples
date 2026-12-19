// 252: libSystem: the C library under std
//
// On macOS, every program is linked to libSystem, which holds the C
// standard library and the system calls. std is built on top of it: when you
// call std::process::id(), std calls getpid() from libSystem. You can call
// those functions yourself with extern "C" (lesson 206), which is how to
// reach things that std does not offer.
//
// This section works only on macOS. Elsewhere, the lessons just say so.
//
// Run: ./run 252

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CStr, c_char, c_int};

    // From <unistd.h>. The types: pid_t and uid_t are both 32-bit there.
    unsafe extern "C" {
        safe fn getpid() -> i32;
        safe fn getppid() -> i32;
        safe fn getuid() -> u32;
        unsafe fn gethostname(name: *mut c_char, length: usize) -> c_int;
    }

    pub fn main() {
        println!("getpid() = {}, std::process::id() = {}", getpid(), std::process::id());
        println!("parent: {}", getppid()); // the ./run script, or cargo
        println!("user id: {}", getuid());

        // C functions that give back text usually fill a buffer you provide.
        let mut buffer = [0 as c_char; 256];
        // SAFETY: the buffer is writable and as long as we say.
        let result = unsafe { gethostname(buffer.as_mut_ptr(), buffer.len()) };
        assert_eq!(result, 0);
        // SAFETY: gethostname wrote a zero-terminated string into the buffer.
        let name = unsafe { CStr::from_ptr(buffer.as_ptr()) };
        println!("host name: {}", name.to_string_lossy());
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

// TRY IT: declare and call getlogin(), which returns a *const c_char (or
// null), and print the login name.
