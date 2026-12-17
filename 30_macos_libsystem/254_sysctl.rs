// 254: sysctl: asking the kernel
//
// sysctlbyname reads kernel settings by name, such as "hw.ncpu" (the number
// of processors) or "kern.osrelease". `sysctl -a` in a terminal lists them
// all. It writes the value into a buffer you give it, and the value's type
// depends on the name: you must know it.
//
// For values of unknown length, such as text, call it twice: first with no
// buffer, to learn the size, then with a buffer of that size.
//
// Run: ./run 254

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CStr, CString, c_char, c_int, c_void};
    use std::io;

    unsafe extern "C" {
        unsafe fn sysctlbyname(name: *const c_char, old: *mut c_void, old_length: *mut usize, new: *mut c_void, new_length: usize) -> c_int;
    }

    // Reads a value of a fixed size, such as an i32 or a u64.
    fn sysctl_value<T: Copy + Default>(name: &str) -> io::Result<T> {
        let name = CString::new(name).unwrap();
        let mut value = T::default();
        let mut length = size_of::<T>();
        // SAFETY: value is writable for `length` bytes, and sysctlbyname
        // writes at most that many. We do not set a new value.
        let result = unsafe { sysctlbyname(name.as_ptr(), (&raw mut value).cast(), &mut length, std::ptr::null_mut(), 0) };
        if result != 0 {
            return Err(io::Error::last_os_error()); // errno (lesson 256)
        }
        Ok(value)
    }

    fn sysctl_text(name: &str) -> io::Result<String> {
        let name = CString::new(name).unwrap();
        let mut length = 0;
        // SAFETY: a null buffer asks only for the length.
        let result = unsafe { sysctlbyname(name.as_ptr(), std::ptr::null_mut(), &mut length, std::ptr::null_mut(), 0) };
        if result != 0 {
            return Err(io::Error::last_os_error());
        }
        let mut buffer = vec![0_u8; length];
        // SAFETY: the buffer has room for `length` bytes.
        let result = unsafe { sysctlbyname(name.as_ptr(), buffer.as_mut_ptr().cast(), &mut length, std::ptr::null_mut(), 0) };
        if result != 0 {
            return Err(io::Error::last_os_error());
        }
        let text = CStr::from_bytes_until_nul(&buffer).map_err(|_| io::Error::other("no zero byte"))?;
        Ok(text.to_string_lossy().into_owned())
    }

    pub fn main() -> io::Result<()> {
        let cpus: i32 = sysctl_value("hw.ncpu")?;
        let memory: u64 = sysctl_value("hw.memsize")?;
        println!("{cpus} processors, {} GB of memory", memory / (1 << 30));
        println!("std agrees: {:?}", std::thread::available_parallelism().map(|n| n.get()));

        println!("{} {}", sysctl_text("kern.ostype")?, sysctl_text("kern.osrelease")?);
        println!("{}", sysctl_text("machdep.cpu.brand_string")?);
        println!("macOS {}", sysctl_text("kern.osproductversion")?);

        // A wrong name is an error from the system.
        let missing = sysctl_value::<i32>("hw.no_such_thing");
        println!("{:?}", missing.map_err(|error| error.kind()));
        Ok(())
    }
}

#[cfg(target_os = "macos")]
fn main() -> std::io::Result<()> {
    mac::main()
}

#[cfg(not(target_os = "macos"))]
fn main() {
    println!("This lesson needs macOS.");
}

// TRY IT: read "kern.boottime", a struct timeval { tv_sec: i64, tv_usec:
// i32 } (#[repr(C)], with Default derived), and print how long ago the
// computer started.
