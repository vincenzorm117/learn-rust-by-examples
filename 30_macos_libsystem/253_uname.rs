// 253: C structs: uname
//
// Many C functions fill in a struct. To call them, write the same struct in
// Rust with #[repr(C)], which lays the fields out the way C does. The field
// types and sizes must match the C header exactly, or the function writes in
// the wrong places. On macOS, <sys/utsname.h> has five fields of 256 chars.
//
// Run: ./run 253

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CStr, c_char, c_int};

    #[repr(C)]
    struct UtsName {
        sysname: [c_char; 256],
        nodename: [c_char; 256],
        release: [c_char; 256],
        version: [c_char; 256],
        machine: [c_char; 256],
    }

    unsafe extern "C" {
        unsafe fn uname(name: *mut UtsName) -> c_int;
    }

    fn text(field: &[c_char; 256]) -> String {
        // SAFETY: uname fills each field with a zero-terminated string.
        unsafe { CStr::from_ptr(field.as_ptr()) }.to_string_lossy().into_owned()
    }

    pub fn main() {
        // C does not care about initialising; Rust does. Zeroes are a valid
        // UtsName, so start from that.
        let mut name = UtsName { sysname: [0; 256], nodename: [0; 256], release: [0; 256], version: [0; 256], machine: [0; 256] };
        // SAFETY: name is a valid, writable UtsName with the C layout.
        let result = unsafe { uname(&mut name) };
        assert_eq!(result, 0);

        println!("system:  {}", text(&name.sysname));
        println!("release: {}", text(&name.release)); // the Darwin version
        println!("machine: {}", text(&name.machine)); // arm64 or x86_64
        println!("version: {}", text(&name.version));
        println!("size of UtsName: {} bytes", std::mem::size_of::<UtsName>());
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

// TRY IT: compare the output with the shell command `uname -a`.
