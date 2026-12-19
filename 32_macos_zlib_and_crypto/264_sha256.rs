// 264: CommonCrypto: SHA-256
//
// A cryptographic hash such as SHA-256 turns data into 32 bytes, its
// "fingerprint". Unlike a checksum, nobody can find different data with the
// same fingerprint, so it proves data has not been changed, even on purpose.
// Git, package managers and TLS all rely on such hashes.
//
// macOS provides them in CommonCrypto, which is part of libSystem, so no
// #[link] is needed. CC_SHA256 hashes a buffer in one call. For data that
// arrives in pieces, Init/Update/Final keep a context struct between calls;
// we only need its size, not its fields.
//
// Run: ./run 264

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{c_int, c_uint};

    // From <CommonCrypto/CommonDigest.h>: 104 bytes, aligned like a u32.
    #[repr(C)]
    struct Sha256Context {
        state: [u32; 26],
    }

    unsafe extern "C" {
        unsafe fn CC_SHA256(data: *const u8, length: c_uint, digest: *mut u8) -> *mut u8;
        unsafe fn CC_SHA256_Init(context: *mut Sha256Context) -> c_int;
        unsafe fn CC_SHA256_Update(context: *mut Sha256Context, data: *const u8, length: c_uint) -> c_int;
        unsafe fn CC_SHA256_Final(digest: *mut u8, context: *mut Sha256Context) -> c_int;
    }

    fn sha256(data: &[u8]) -> [u8; 32] {
        let mut digest = [0; 32];
        // SAFETY: data is readable for its length, and digest has room for
        // the 32 bytes that CC_SHA256 writes.
        unsafe { CC_SHA256(data.as_ptr(), data.len() as c_uint, digest.as_mut_ptr()) };
        digest
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    pub fn main() {
        println!("{}", hex(&sha256(b"hello")));
        println!("{}", hex(&sha256(b"hello!")));
        println!("{}", hex(&sha256(b"")));

        // Piece by piece.
        let mut context = Sha256Context { state: [0; 26] };
        let mut digest = [0; 32];
        // SAFETY: the context is a writable block of the right size, used
        // only between Init and Final; the pieces are readable.
        unsafe {
            CC_SHA256_Init(&mut context);
            for piece in [&b"hel"[..], b"lo"] {
                CC_SHA256_Update(&mut context, piece.as_ptr(), piece.len() as c_uint);
            }
            CC_SHA256_Final(digest.as_mut_ptr(), &mut context);
        }
        println!("{} (in pieces)", hex(&digest));

        // The same as `shasum -a 256 Cargo.toml` in a terminal.
        let file = std::fs::read("Cargo.toml").unwrap();
        println!("{}  Cargo.toml", hex(&sha256(&file)));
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

// TRY IT: find a number n so that sha256 of "hello n" starts with "0000".
// This is the "proof of work" that Bitcoin mining does, at a far larger
// scale.
