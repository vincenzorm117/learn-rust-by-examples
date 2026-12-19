// 255: Local time with localtime_r and strftime
//
// The standard library has no time zones (lesson 230), but the C library
// does: localtime_r turns a timestamp into a date in the computer's time
// zone, filling a struct tm, and strftime formats one, with codes such as
// %Y for the year (see `man strftime`).
//
// struct tm on macOS has two fields at the end that C's standard does not
// mention: the offset from UTC, and the zone's name.
//
// Run: ./run 255

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CStr, CString, c_char, c_int, c_long};

    #[repr(C)]
    struct Tm {
        tm_sec: c_int,
        tm_min: c_int,
        tm_hour: c_int,
        tm_mday: c_int,
        tm_mon: c_int,  // 0 = January
        tm_year: c_int, // years since 1900
        tm_wday: c_int, // 0 = Sunday
        tm_yday: c_int,
        tm_isdst: c_int, // summer time?
        tm_gmtoff: c_long, // seconds east of UTC
        tm_zone: *const c_char,
    }

    unsafe extern "C" {
        unsafe fn time(out: *mut i64) -> i64;
        unsafe fn localtime_r(timestamp: *const i64, result: *mut Tm) -> *mut Tm;
        unsafe fn gmtime_r(timestamp: *const i64, result: *mut Tm) -> *mut Tm;
        unsafe fn strftime(buffer: *mut c_char, size: usize, format: *const c_char, tm: *const Tm) -> usize;
    }

    fn empty_tm() -> Tm {
        Tm { tm_sec: 0, tm_min: 0, tm_hour: 0, tm_mday: 0, tm_mon: 0, tm_year: 0, tm_wday: 0, tm_yday: 0, tm_isdst: 0, tm_gmtoff: 0, tm_zone: std::ptr::null() }
    }

    fn format(tm: &Tm, format: &str) -> String {
        let format = CString::new(format).unwrap();
        let mut buffer = [0 as c_char; 128];
        // SAFETY: the buffer is writable for its length; strftime answers 0
        // if the result does not fit.
        let length = unsafe { strftime(buffer.as_mut_ptr(), buffer.len(), format.as_ptr(), tm) };
        // SAFETY: strftime wrote a zero-terminated string.
        let text = unsafe { CStr::from_ptr(buffer.as_ptr()) };
        assert!(length > 0 || format.is_empty());
        text.to_string_lossy().into_owned()
    }

    pub fn main() {
        // SAFETY: time accepts a null pointer and then only returns the value.
        let now = unsafe { time(std::ptr::null_mut()) };
        println!("timestamp: {now}");

        let mut local = empty_tm();
        // SAFETY: both pointers are valid; local is fully written.
        unsafe { localtime_r(&now, &mut local) };
        let mut utc = empty_tm();
        // SAFETY: as above.
        unsafe { gmtime_r(&now, &mut utc) };

        println!("local: {}", format(&local, "%A %Y-%m-%d %H:%M:%S %Z"));
        println!("utc:   {}", format(&utc, "%A %Y-%m-%d %H:%M:%S %Z"));
        println!("{} hours from UTC, summer time: {}", local.tm_gmtoff as f64 / 3600.0, local.tm_isdst > 0);
        // SAFETY: localtime_r points tm_zone at a string that lives on.
        println!("zone name: {:?}", unsafe { CStr::from_ptr(local.tm_zone) });
        println!("{} {}", local.tm_year + 1900, local.tm_mon + 1);
        println!("{}", format(&local, "day %j of the year, week %V"));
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

// TRY IT: run it with another time zone: TZ=Asia/Tokyo ./run 255
