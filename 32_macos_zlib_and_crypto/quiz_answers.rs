// Worked answers for quiz 32: zlib and CommonCrypto
//
// There is often more than one good answer. If the tests pass, yours is fine.

use std::ffi::{c_int, c_uint, c_ulong, c_void};
use std::io::{self, Read};

// Everything you need, declared for you, as in the lessons.
#[link(name = "z")]
unsafe extern "C" {
    fn crc32(crc: c_ulong, data: *const u8, length: c_uint) -> c_ulong;
    fn compressBound(source_length: c_ulong) -> c_ulong;
    fn compress2(dest: *mut u8, dest_length: *mut c_ulong, source: *const u8, source_length: c_ulong, level: c_int) -> c_int;
    fn uncompress(dest: *mut u8, dest_length: *mut c_ulong, source: *const u8, source_length: c_ulong) -> c_int;
}

#[repr(C)]
struct Sha256Context {
    state: [u32; 26],
}

unsafe extern "C" {
    fn CC_SHA256(data: *const u8, length: c_uint, digest: *mut u8) -> *mut u8;
    fn CC_SHA256_Init(context: *mut Sha256Context) -> c_int;
    fn CC_SHA256_Update(context: *mut Sha256Context, data: *const u8, length: c_uint) -> c_int;
    fn CC_SHA256_Final(digest: *mut u8, context: *mut Sha256Context) -> c_int;
    fn CCHmac(algorithm: c_int, key: *const c_void, key_length: usize, data: *const c_void, data_length: usize, mac_out: *mut c_void);
    fn arc4random_uniform(upper_bound: u32) -> u32;
}

const Z_OK: c_int = 0;
const KCC_HMAC_ALG_SHA256: c_int = 2;

// 1. The CRC-32 of some bytes, as 8 lowercase hex digits. (Lesson 262)
fn crc32_hex(data: &[u8]) -> String {
    // SAFETY: data is readable for its length.
    let crc = unsafe { crc32(0, data.as_ptr(), data.len() as c_uint) };
    format!("{crc:08x}")
}

// 2. The CRC-32 of everything a reader holds, read in pieces of 4096 bytes.
// (Lesson 262)
fn crc32_of_reader(mut reader: impl Read) -> io::Result<u32> {
    let mut buffer = [0; 4096];
    let mut crc: c_ulong = 0;
    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 {
            return Ok(crc as u32);
        }
        // SAFETY: the first `count` bytes of buffer are readable.
        crc = unsafe { crc32(crc, buffer.as_ptr(), count as c_uint) };
    }
}

// 3. Compress at level 9, and put the original length in front, as 8 bytes
// from u64::to_le_bytes. (Lesson 263)
fn pack(data: &[u8]) -> Vec<u8> {
    // SAFETY: compressBound only does arithmetic.
    let bound = unsafe { compressBound(data.len() as c_ulong) };
    let mut output = vec![0; 8 + bound as usize];
    output[..8].copy_from_slice(&(data.len() as u64).to_le_bytes());
    let mut length = bound;
    // SAFETY: the output after the header is writable for `bound` bytes.
    let code = unsafe { compress2(output[8..].as_mut_ptr(), &mut length, data.as_ptr(), data.len() as c_ulong, 9) };
    assert_eq!(code, Z_OK);
    output.truncate(8 + length as usize);
    output
}

// 4. Undo pack. Answer Err("too short") if there is no complete length, and
// Err("damaged") if zlib fails, or the result is not the promised length.
// (Lesson 263)
fn unpack(packed: &[u8]) -> Result<Vec<u8>, String> {
    let (header, body) = packed.split_at_checked(8).ok_or("too short")?;
    let size = u64::from_le_bytes(header.try_into().unwrap()) as usize;
    let mut output = vec![0; size];
    let mut length = size as c_ulong;
    // SAFETY: output is writable for `length` bytes, body readable.
    let code = unsafe { uncompress(output.as_mut_ptr(), &mut length, body.as_ptr(), body.len() as c_ulong) };
    if code != Z_OK || length as usize != size {
        return Err("damaged".to_string());
    }
    Ok(output)
}

// 5. SHA-256 as 64 lowercase hex digits. (Lesson 264)
fn sha256_hex(data: &[u8]) -> String {
    let mut digest = [0_u8; 32];
    // SAFETY: data is readable, and digest has room for 32 bytes.
    unsafe { CC_SHA256(data.as_ptr(), data.len() as c_uint, digest.as_mut_ptr()) };
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

// 6. The SHA-256 of a file, read in pieces with Init/Update/Final, so that
// even a huge file needs little memory. (Lesson 264)
fn file_sha256(path: &str) -> io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut context = Sha256Context { state: [0; 26] };
    // SAFETY: the context is writable and the right size.
    unsafe { CC_SHA256_Init(&mut context) };
    let mut buffer = [0; 65536];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        // SAFETY: the first `count` bytes of buffer are readable.
        unsafe { CC_SHA256_Update(&mut context, buffer.as_ptr(), count as c_uint) };
    }
    let mut digest = [0_u8; 32];
    // SAFETY: digest has room for 32 bytes.
    unsafe { CC_SHA256_Final(digest.as_mut_ptr(), &mut context) };
    Ok(digest.iter().map(|byte| format!("{byte:02x}")).collect())
}

// 7. Sign a message with HMAC-SHA256 (answer the hex), and verify a hex
// signature, comparing in constant time. (Lesson 265)
fn hmac(key: &str, message: &str) -> [u8; 32] {
    let mut mac = [0; 32];
    // SAFETY: key and message are readable, mac has room for 32 bytes.
    unsafe { CCHmac(KCC_HMAC_ALG_SHA256, key.as_ptr().cast(), key.len(), message.as_ptr().cast(), message.len(), mac.as_mut_ptr().cast()) };
    mac
}

fn sign(key: &str, message: &str) -> String {
    hmac(key, message).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn verify(key: &str, message: &str, signature: &str) -> bool {
    // Comparing the hex texts in constant time is as good as comparing bytes.
    let expected = sign(key, message);
    expected.len() == signature.len()
        && expected.bytes().zip(signature.bytes()).fold(0, |difference, (a, b)| difference | (a ^ b)) == 0
}

// 8. A random token for links and sessions: `length` characters, each
// chosen fairly from A-Z, a-z, 0-9, - and _. (Lesson 266)
fn random_token(length: usize) -> String {
    const CHARACTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    (0..length)
        // SAFETY: arc4random_uniform has no preconditions.
        .map(|_| CHARACTERS[unsafe { arc4random_uniform(CHARACTERS.len() as u32) } as usize] as char)
        .collect()
}
