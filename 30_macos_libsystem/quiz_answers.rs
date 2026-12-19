// Worked answers for quiz 30: libSystem
//
// There is often more than one good answer. If the tests pass, yours is fine.

use std::ffi::{CStr, CString, c_char, c_int, c_long, c_void};
use std::io;

unsafe extern "C" {
    safe fn getpid() -> i32;
    safe fn getppid() -> i32;
    unsafe fn gethostname(name: *mut c_char, length: usize) -> c_int;
    unsafe fn uname(name: *mut UtsName) -> c_int;
    unsafe fn sysctlbyname(name: *const c_char, old: *mut c_void, old_length: *mut usize, new: *mut c_void, new_length: usize) -> c_int;
    unsafe fn localtime_r(timestamp: *const i64, result: *mut Tm) -> *mut Tm;
    unsafe fn strftime(buffer: *mut c_char, size: usize, format: *const c_char, tm: *const Tm) -> usize;
    unsafe fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    unsafe fn strerror(code: c_int) -> *const c_char;
}

// 1. The ids of this process and of its parent, from getpid and getppid.
// (Lesson 252)
fn process_ids() -> (i32, i32) {
    (getpid(), getppid())
}

// 2. The computer's host name, from gethostname. (Lesson 252)
fn host_name() -> io::Result<String> {
    let mut buffer = [0 as c_char; 256];
    // SAFETY: the buffer is writable for its whole length.
    if unsafe { gethostname(buffer.as_mut_ptr(), buffer.len()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: gethostname wrote a zero-terminated string.
    Ok(unsafe { CStr::from_ptr(buffer.as_ptr()) }.to_string_lossy().into_owned())
}

// 3. The kind of processor, the `machine` field of uname, such as "arm64".
// (Lesson 253)
#[repr(C)]
struct UtsName {
    sysname: [c_char; 256],
    nodename: [c_char; 256],
    release: [c_char; 256],
    version: [c_char; 256],
    machine: [c_char; 256],
}

fn machine() -> String {
    let mut name = UtsName { sysname: [0; 256], nodename: [0; 256], release: [0; 256], version: [0; 256], machine: [0; 256] };
    // SAFETY: name has the C layout and is writable.
    let result = unsafe { uname(&mut name) };
    assert_eq!(result, 0, "uname failed");
    // SAFETY: uname wrote a zero-terminated string.
    unsafe { CStr::from_ptr(name.machine.as_ptr()) }.to_string_lossy().into_owned()
}

// 4. A whole-number sysctl value. Some are 4 bytes (such as hw.ncpu) and
// some 8 (such as hw.memsize): give sysctlbyname an 8-byte buffer, and use
// the length it reports to tell which. (Lesson 254)
fn sysctl_number(name: &str) -> io::Result<u64> {
    let name = CString::new(name)?;
    let mut buffer = [0_u8; 8];
    let mut length = buffer.len();
    // SAFETY: the buffer is writable for `length` bytes.
    let result = unsafe { sysctlbyname(name.as_ptr(), buffer.as_mut_ptr().cast(), &mut length, std::ptr::null_mut(), 0) };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    match length {
        4 => Ok(u64::from(u32::from_ne_bytes(buffer[..4].try_into().unwrap()))),
        8 => Ok(u64::from_ne_bytes(buffer)),
        _ => Err(io::Error::other(format!("a value of {length} bytes is not a number"))),
    }
}

// 5. A text sysctl value, such as kern.ostype, without the zero byte at the
// end. Ask for the length first. (Lesson 254)
fn sysctl_text(name: &str) -> io::Result<String> {
    let name = CString::new(name)?;
    let mut length = 0;
    // SAFETY: a null buffer only asks for the length.
    if unsafe { sysctlbyname(name.as_ptr(), std::ptr::null_mut(), &mut length, std::ptr::null_mut(), 0) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let mut buffer = vec![0_u8; length];
    // SAFETY: the buffer is writable for `length` bytes.
    if unsafe { sysctlbyname(name.as_ptr(), buffer.as_mut_ptr().cast(), &mut length, std::ptr::null_mut(), 0) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let text = CStr::from_bytes_until_nul(&buffer).map_err(|_| io::Error::other("not text"))?;
    Ok(text.to_string_lossy().into_owned())
}

// 6. Format a timestamp in the local time zone with localtime_r and
// strftime, such as format_local(0, "%Y") -> "1969" in America. (Lesson 255)
#[repr(C)]
struct Tm {
    tm_sec: c_int,
    tm_min: c_int,
    tm_hour: c_int,
    tm_mday: c_int,
    tm_mon: c_int,
    tm_year: c_int,
    tm_wday: c_int,
    tm_yday: c_int,
    tm_isdst: c_int,
    tm_gmtoff: c_long,
    tm_zone: *const c_char,
}

fn format_local(timestamp: i64, format: &str) -> String {
    let mut tm = Tm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 0,
        tm_mon: 0,
        tm_year: 0,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
        tm_gmtoff: 0,
        tm_zone: std::ptr::null(),
    };
    // SAFETY: both pointers are valid, and tm is writable.
    unsafe { localtime_r(&timestamp, &mut tm) };
    let format = CString::new(format).unwrap();
    let mut buffer = [0 as c_char; 256];
    // SAFETY: the buffer is writable for its length, and tm is filled in.
    let length = unsafe { strftime(buffer.as_mut_ptr(), buffer.len(), format.as_ptr(), &tm) };
    let bytes: Vec<u8> = buffer[..length].iter().map(|&c| c as u8).collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

// 7. Open a file for reading with the C function open (flags 0 mean read
// only), and answer its file descriptor, or the error from errno. (Lesson
// 256)
fn c_open(path: &str) -> io::Result<c_int> {
    let path = CString::new(path)?;
    // SAFETY: path is a valid C string.
    let fd = unsafe { open(path.as_ptr(), 0) };
    if fd == -1 { Err(io::Error::last_os_error()) } else { Ok(fd) }
}

// 8. The C library's message for an errno value, from strerror. (Lesson 256)
fn error_message(code: i32) -> String {
    // SAFETY: strerror returns a valid C string for any number.
    unsafe { CStr::from_ptr(strerror(code)) }.to_string_lossy().into_owned()
}
