// 262: zlib: checksums
//
// zlib is the compression library behind gzip, zip and PNG, and macOS ships
// it as libz. Besides compressing (lesson 263) it computes checksums: CRC-32
// and Adler-32 turn any amount of data into one 32-bit number, which changes
// if even one bit of the data does. They detect accidents, such as a broken
// download, but not deliberate changes; for that, see SHA-256 (lesson 264).
//
// Both can be computed piece by piece: pass in the value so far.
//
// Run: ./run 262

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CStr, c_char, c_uint, c_ulong};

    // zlib's own type names: uLong is C's unsigned long, uInt is unsigned
    // int, and Bytef is a byte.
    #[link(name = "z")]
    unsafe extern "C" {
        safe fn zlibVersion() -> *const c_char;
        unsafe fn crc32(crc: c_ulong, data: *const u8, length: c_uint) -> c_ulong;
        unsafe fn adler32(adler: c_ulong, data: *const u8, length: c_uint) -> c_ulong;
    }

    fn crc32_of(start: u32, data: &[u8]) -> u32 {
        let length = c_uint::try_from(data.len()).expect("too long for one call");
        // SAFETY: data is valid for `length` bytes.
        unsafe { crc32(start.into(), data.as_ptr(), length) as u32 }
    }

    pub fn main() {
        // SAFETY: zlibVersion returns a static C string.
        println!("zlib {}", unsafe { CStr::from_ptr(zlibVersion()) }.to_string_lossy());

        let message = b"The quick brown fox jumps over the lazy dog";
        println!("crc32:   {:08x}", crc32_of(0, message));
        // SAFETY: as above, and the start value for Adler-32 is 1.
        println!("adler32: {:08x}", unsafe { adler32(1, message.as_ptr(), message.len() as c_uint) });

        // One changed letter gives a completely different checksum.
        println!("crc32:   {:08x} (dog -> cog)", crc32_of(0, b"The quick brown fox jumps over the lazy cog"));

        // Piece by piece gives the same result as all at once.
        let (first, second) = message.split_at(10);
        println!("crc32:   {:08x} (in two pieces)", crc32_of(crc32_of(0, first), second));

        // Checking a file.
        let file = std::fs::read("Cargo.toml").unwrap();
        println!("Cargo.toml: {} bytes, crc32 {:08x}", file.len(), crc32_of(0, &file));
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

// TRY IT: compute the CRC-32 of a large file by reading it in pieces of
// 64 KB with a BufReader (lesson 239) and passing the running value along.
