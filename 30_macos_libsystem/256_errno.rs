// 256: When C functions fail: errno
//
// Most C functions report failure with a special return value, such as -1,
// and leave the reason in a per-thread variable called errno: a number such
// as 2 (ENOENT, no such file). std reads it for you with
// io::Error::last_os_error(), which turns it into an io::Error with a kind
// and a message. Read it right after the failing call: later calls may
// overwrite it.
//
// Run: ./run 256

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CStr, CString, c_char, c_int, c_void};
    use std::io;

    const O_RDONLY: c_int = 0;

    unsafe extern "C" {
        unsafe fn open(path: *const c_char, flags: c_int, ...) -> c_int; // ... : C's variable arguments
        unsafe fn read(fd: c_int, buffer: *mut c_void, count: usize) -> isize;
        unsafe fn close(fd: c_int) -> c_int;
        unsafe fn strerror(code: c_int) -> *const c_char;
    }

    // A safe wrapper in the style of std: Result instead of -1 and errno.
    fn open_for_reading(path: &str) -> io::Result<c_int> {
        let path = CString::new(path)?; // a zero byte in the path is an error too
        // SAFETY: path is a valid C string.
        let fd = unsafe { open(path.as_ptr(), O_RDONLY) };
        if fd == -1 { Err(io::Error::last_os_error()) } else { Ok(fd) }
    }

    pub fn main() {
        match open_for_reading("Cargo.toml") {
            Ok(fd) => {
                let mut buffer = [0; 9];
                // SAFETY: fd is open, and the buffer has room for 9 bytes.
                let count = unsafe { read(fd, buffer.as_mut_ptr().cast(), buffer.len()) };
                println!("fd {fd}: read {count} bytes: {:?}", String::from_utf8_lossy(&buffer));
                // SAFETY: fd is open, and not used after this.
                unsafe { close(fd) };
            }
            Err(error) => println!("{error}"),
        }

        for path in ["/no/such/file", "/var/root/secret", "/"] {
            match open_for_reading(path) {
                Ok(fd) => {
                    println!("{path}: opened as {fd} (a folder can be opened too)");
                    // SAFETY: fd is open, and not used after this.
                    unsafe { close(fd) };
                }
                Err(error) => println!("{path}: errno {:?}, {:?}, {error}", error.raw_os_error(), error.kind()),
            }
        }

        // strerror gives the C library's message for an errno value.
        for code in [1, 2, 13, 17] {
            // SAFETY: strerror returns a valid, static C string.
            let message = unsafe { CStr::from_ptr(strerror(code)) };
            println!("{code}: {}", message.to_string_lossy());
        }
        // std can make an io::Error from a code, too.
        println!("{:?}", io::Error::from_raw_os_error(28).kind());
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

// TRY IT: wrap read in a safe function that answers io::Result<usize>.
