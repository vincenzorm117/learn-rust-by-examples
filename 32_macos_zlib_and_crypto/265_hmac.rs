// 265: CommonCrypto: HMAC, signing messages
//
// A hash proves data is unchanged only if the hash itself cannot be
// replaced. An HMAC mixes a secret key into the hash: only someone with the
// key can make a valid one. Web services use it to sign cookies and
// webhooks: the receiver recomputes the HMAC and compares.
//
// Compare signatures in constant time: an ordinary == stops at the first
// difference, and the time that takes can leak how much of a guess is right.
//
// Run: ./run 265

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{c_int, c_void};

    unsafe extern "C" {
        unsafe fn CCHmac(algorithm: c_int, key: *const c_void, key_length: usize, data: *const c_void, data_length: usize, mac_out: *mut c_void);
    }
    const KCC_HMAC_ALG_SHA256: c_int = 2; // kCCHmacAlgSHA256

    fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
        let mut mac = [0; 32];
        // SAFETY: key and data are readable for their lengths, and mac has
        // room for a SHA-256 result.
        unsafe { CCHmac(KCC_HMAC_ALG_SHA256, key.as_ptr().cast(), key.len(), data.as_ptr().cast(), data.len(), mac.as_mut_ptr().cast()) };
        mac
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    // Looks at every byte, whatever happens, so the time is always the same.
    fn same(a: &[u8], b: &[u8]) -> bool {
        a.len() == b.len() && a.iter().zip(b).fold(0, |difference, (x, y)| difference | (x ^ y)) == 0
    }

    pub fn main() {
        let key = b"server secret";
        let message = b"user=ada;role=reader";
        let signature = hmac_sha256(key, message);
        println!("{} {}", String::from_utf8_lossy(message), hex(&signature));

        // The receiver checks the message it got.
        let check = |message: &[u8], signature: &[u8]| same(&hmac_sha256(key, message), signature);
        println!("genuine:  {}", check(message, &signature));
        println!("tampered: {}", check(b"user=ada;role=admin", &signature));

        // Without the key, an attacker cannot make the right signature.
        let forged = hmac_sha256(b"a guess", b"user=ada;role=admin");
        println!("forged:   {}", check(b"user=ada;role=admin", &forged));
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

// TRY IT: check the HMAC against the shell:
// printf 'user=ada;role=reader' | openssl dgst -sha256 -hmac 'server secret'
