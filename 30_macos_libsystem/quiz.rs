// Quiz 30: libSystem (lessons 252-256)
//
// Replace each todo!() with your own code, then run: ./quiz 30
// Check just one challenge, such as number 3: ./quiz 30 3
// Worked answers: quiz_answers.rs, next to this file
//
// This quiz needs macOS: on other systems it has no tests. The tests compare
// your answers with shell commands such as uname and sysctl. Write a
// // SAFETY: comment next to every unsafe block (section 21).

#![cfg(target_os = "macos")]
#![allow(unused)]

use std::ffi::{CStr, CString, c_char, c_int, c_long, c_void};
use std::io;

// Declare the C functions you need here, as in the lessons.
unsafe extern "C" {
    // for example: safe fn getpid() -> i32;
}

// 1. The ids of this process and of its parent, from getpid and getppid.
// (Lesson 252)
fn process_ids() -> (i32, i32) {
    todo!()
}

// 2. The computer's host name, from gethostname. (Lesson 252)
fn host_name() -> io::Result<String> {
    todo!()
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
    todo!()
}

// 4. A whole-number sysctl value. Some are 4 bytes (such as hw.ncpu) and
// some 8 (such as hw.memsize): give sysctlbyname an 8-byte buffer, and use
// the length it reports to tell which. (Lesson 254)
fn sysctl_number(name: &str) -> io::Result<u64> {
    todo!()
}

// 5. A text sysctl value, such as kern.ostype, without the zero byte at the
// end. Ask for the length first. (Lesson 254)
fn sysctl_text(name: &str) -> io::Result<String> {
    todo!()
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
    todo!()
}

// 7. Open a file for reading with the C function open (flags 0 mean read
// only), and answer its file descriptor, or the error from errno. (Lesson
// 256)
fn c_open(path: &str) -> io::Result<c_int> {
    todo!()
}

// 8. The C library's message for an errno value, from strerror. (Lesson 256)
fn error_message(code: i32) -> String {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

use std::process::Command;

// What a command prints, trimmed.
fn shell(program: &str, args: &[&str]) -> String {
    let output = Command::new(program).args(args).output().unwrap();
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

unsafe extern "C" {
    #[link_name = "close"]
    fn close_for_tests(fd: c_int) -> c_int;
}

#[test]
fn c01_process_ids() {
    let (pid, parent) = process_ids();
    assert_eq!(pid as u32, std::process::id());
    assert_eq!(parent as u32, std::os::unix::process::parent_id());
}

#[test]
fn c02_host_name() {
    assert_eq!(host_name().unwrap(), shell("hostname", &[]));
}

#[test]
fn c03_machine() {
    assert_eq!(machine(), shell("uname", &["-m"]));
}

#[test]
fn c04_sysctl_number() {
    assert_eq!(sysctl_number("hw.ncpu").unwrap().to_string(), shell("sysctl", &["-n", "hw.ncpu"]));
    assert_eq!(sysctl_number("hw.memsize").unwrap().to_string(), shell("sysctl", &["-n", "hw.memsize"]));
    assert_eq!(sysctl_number("hw.nothing.here").unwrap_err().kind(), io::ErrorKind::NotFound);
}

#[test]
fn c05_sysctl_text() {
    assert_eq!(sysctl_text("kern.ostype").unwrap(), "Darwin");
    assert_eq!(sysctl_text("kern.osrelease").unwrap(), shell("uname", &["-r"]));
    assert!(sysctl_text("kern.nothing.here").is_err());
}

#[test]
fn c06_format_local() {
    for timestamp in [0_i64, 951_827_405, 1_797_534_794] {
        let expected = shell("date", &["-r", &timestamp.to_string(), "+%Y-%m-%d %H:%M %Z"]);
        assert_eq!(format_local(timestamp, "%Y-%m-%d %H:%M %Z"), expected);
    }
    assert_eq!(format_local(0, "plain text"), "plain text");
}

#[test]
fn c07_c_open() {
    let fd = c_open("Cargo.toml").unwrap();
    assert!(fd > 2, "0, 1 and 2 are stdin, stdout and stderr");
    unsafe { close_for_tests(fd) };
    assert_eq!(c_open("/no/such/file").unwrap_err().kind(), io::ErrorKind::NotFound);
    assert_eq!(c_open("/no/such/file").unwrap_err().raw_os_error(), Some(2));
    assert!(c_open("bad\0path").is_err());
}

#[test]
fn c08_error_message() {
    assert_eq!(error_message(2), "No such file or directory");
    assert_eq!(error_message(13), "Permission denied");
}
