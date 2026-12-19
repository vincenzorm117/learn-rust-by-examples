// Quiz 32: zlib and CommonCrypto (lessons 262-266)
//
// Replace each todo!() with your own code, then run: ./quiz 32
// Check just one challenge, such as number 3: ./quiz 32 3
// Worked answers: quiz_answers.rs, next to this file
//
// This quiz needs macOS: on other systems it has no tests. Write a
// // SAFETY: comment next to every unsafe block.

#![cfg(target_os = "macos")]
#![allow(unused)]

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
    todo!()
}

// 2. The CRC-32 of everything a reader holds, read in pieces of 4096 bytes.
// (Lesson 262)
fn crc32_of_reader(mut reader: impl Read) -> io::Result<u32> {
    todo!()
}

// 3. Compress at level 9, and put the original length in front, as 8 bytes
// from u64::to_le_bytes. (Lesson 263)
fn pack(data: &[u8]) -> Vec<u8> {
    todo!()
}

// 4. Undo pack. Answer Err("too short") if there is no complete length, and
// Err("damaged") if zlib fails, or the result is not the promised length.
// (Lesson 263)
fn unpack(packed: &[u8]) -> Result<Vec<u8>, String> {
    todo!()
}

// 5. SHA-256 as 64 lowercase hex digits. (Lesson 264)
fn sha256_hex(data: &[u8]) -> String {
    todo!()
}

// 6. The SHA-256 of a file, read in pieces with Init/Update/Final, so that
// even a huge file needs little memory. (Lesson 264)
fn file_sha256(path: &str) -> io::Result<String> {
    todo!()
}

// 7. Sign a message with HMAC-SHA256 (answer the hex), and verify a hex
// signature, comparing in constant time. (Lesson 265)
fn sign(key: &str, message: &str) -> String {
    todo!()
}

fn verify(key: &str, message: &str, signature: &str) -> bool {
    todo!()
}

// 8. A random token for links and sessions: `length` characters, each
// chosen fairly from A-Z, a-z, 0-9, - and _. (Lesson 266)
fn random_token(length: usize) -> String {
    todo!()
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

#[test]
fn c01_crc32_hex() {
    assert_eq!(crc32_hex(b"The quick brown fox jumps over the lazy dog"), "414fa339");
    assert_eq!(crc32_hex(b""), "00000000");
    assert_eq!(crc32_hex(b"a"), "e8b7be43");
}

#[test]
fn c02_crc32_of_reader() {
    let big: Vec<u8> = (0..100_000_u32).map(|n| (n % 251) as u8).collect();
    let whole = u32::from_str_radix(&crc32_hex(&big), 16).unwrap();
    assert_eq!(crc32_of_reader(&big[..]).unwrap(), whole);
    assert_eq!(crc32_of_reader(io::empty()).unwrap(), 0);
}

#[test]
fn c03_pack() {
    let text = "abc".repeat(1000);
    let packed = pack(text.as_bytes());
    assert_eq!(packed[..8], 3000_u64.to_le_bytes());
    assert!(packed.len() < 100, "not compressed: {} bytes", packed.len());
    assert_eq!(pack(b"")[..8], [0; 8]);
}

#[test]
fn c04_unpack() {
    for data in [b"".to_vec(), b"hello".to_vec(), "abc".repeat(1000).into_bytes()] {
        assert_eq!(unpack(&pack(&data)), Ok(data));
    }
    assert_eq!(unpack(b"1234"), Err("too short".to_string()));
    let mut wrong = pack(b"hello hello hello");
    wrong[20] ^= 0x55;
    assert_eq!(unpack(&wrong), Err("damaged".to_string()));
    let mut lying = pack(b"hello");
    lying[0] = 50; // claims 50 bytes
    assert_eq!(unpack(&lying), Err("damaged".to_string()));
}

#[test]
fn c05_sha256_hex() {
    assert_eq!(sha256_hex(b"hello"), "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824");
    assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
}

#[test]
fn c06_file_sha256() {
    let output = std::process::Command::new("shasum").args(["-a", "256", "README.md"]).output().unwrap();
    let expected = String::from_utf8_lossy(&output.stdout).split_whitespace().next().unwrap().to_string();
    assert_eq!(file_sha256("README.md").unwrap(), expected);
    assert_eq!(file_sha256("no/such/file").unwrap_err().kind(), io::ErrorKind::NotFound);
}

#[test]
fn c07_sign_and_verify() {
    // A test case from RFC 4231, which defines HMAC-SHA256.
    let signature = sign("Jefe", "what do ya want for nothing?");
    assert_eq!(signature, "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843");
    assert!(verify("Jefe", "what do ya want for nothing?", &signature));
    assert!(!verify("Jefe", "what do ya want for something?", &signature));
    assert!(!verify("Jeff", "what do ya want for nothing?", &signature));
    assert!(!verify("Jefe", "what do ya want for nothing?", &signature[..60]));
    assert!(!verify("Jefe", "what do ya want for nothing?", "not hex"));
}

#[test]
fn c08_random_token() {
    let token = random_token(32);
    assert_eq!(token.len(), 32);
    assert!(token.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'), "{token}");
    assert_ne!(random_token(32), random_token(32));
    assert_eq!(random_token(0), "");
    // Every allowed character turns up in a long enough token.
    let long = random_token(20_000);
    let mut seen: Vec<char> = long.chars().collect();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 64);
}
