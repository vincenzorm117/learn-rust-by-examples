// 263: zlib: compressing and decompressing
//
// compress2 squeezes a buffer, and uncompress restores it. As usual in C,
// you supply the output buffer, so you must know how big to make it:
// compressBound says the most that compressing n bytes can take, and for
// uncompress you must remember the original size yourself (formats like
// gzip store it in a header). The length is passed by pointer: in, the room
// you have; out, the room used.
//
// Repetitive data shrinks a lot; random data does not shrink at all.
//
// Run: ./run 263

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{c_int, c_ulong};

    #[link(name = "z")]
    unsafe extern "C" {
        safe fn compressBound(source_length: c_ulong) -> c_ulong;
        unsafe fn compress2(dest: *mut u8, dest_length: *mut c_ulong, source: *const u8, source_length: c_ulong, level: c_int) -> c_int;
        unsafe fn uncompress(dest: *mut u8, dest_length: *mut c_ulong, source: *const u8, source_length: c_ulong) -> c_int;
    }

    const Z_OK: c_int = 0;
    const Z_BUF_ERROR: c_int = -5;
    const Z_DATA_ERROR: c_int = -3;

    fn compress(data: &[u8], level: c_int) -> Vec<u8> {
        let mut output = vec![0; compressBound(data.len() as c_ulong) as usize];
        let mut length = output.len() as c_ulong;
        // SAFETY: output is writable for `length` bytes, data readable for
        // its length.
        let code = unsafe { compress2(output.as_mut_ptr(), &mut length, data.as_ptr(), data.len() as c_ulong, level) };
        assert_eq!(code, Z_OK);
        output.truncate(length as usize); // only the part that was used
        output
    }

    fn decompress(data: &[u8], original_size: usize) -> Result<Vec<u8>, String> {
        let mut output = vec![0; original_size];
        let mut length = original_size as c_ulong;
        // SAFETY: as above.
        let code = unsafe { uncompress(output.as_mut_ptr(), &mut length, data.as_ptr(), data.len() as c_ulong) };
        match code {
            Z_OK => {
                output.truncate(length as usize);
                Ok(output)
            }
            Z_BUF_ERROR => Err("the output buffer is too small".to_string()),
            Z_DATA_ERROR => Err("the data is damaged".to_string()),
            other => Err(format!("zlib error {other}")),
        }
    }

    pub fn main() {
        let text = "to be or not to be, that is the question. ".repeat(100);
        for level in [1, 6, 9] {
            // 1 is fastest, 9 smallest, 6 the usual balance.
            println!("level {level}: {} -> {} bytes", text.len(), compress(text.as_bytes(), level).len());
        }

        let packed = compress(text.as_bytes(), 9);
        let unpacked = decompress(&packed, text.len()).unwrap();
        println!("round trip ok: {}", unpacked == text.as_bytes());

        // Bytes that look random do not compress.
        let mut state: u32 = 12345;
        let noise: Vec<u8> = (0..4300)
            .map(|_| {
                state = state.wrapping_mul(1_103_515_245).wrapping_add(12345); // a simple generator
                (state >> 16) as u8
            })
            .collect();
        println!("noise: {} -> {} bytes", noise.len(), compress(&noise, 9).len());

        println!("{:?}", decompress(&packed, 10).map(|_| ()));
        let mut damaged = packed.clone();
        damaged[10] ^= 0xff;
        println!("{:?}", decompress(&damaged, text.len()).map(|_| ()));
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

// TRY IT: store the original size in the first 8 bytes of the compressed
// data (u64::to_le_bytes), so decompress no longer needs to be told.
