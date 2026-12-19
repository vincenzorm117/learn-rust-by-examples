// 266: Secure random numbers
//
// The standard library has no random numbers (section 36 uses the rand
// crate). The operating system does: arc4random_buf in libSystem fills a
// buffer with random bytes that are good enough for keys and passwords, and
// arc4random_uniform picks a number below a limit without bias.
//
// Bias matters: random_u32 % 6 is not quite fair, because 2^32 is not a
// multiple of 6. arc4random_uniform avoids that.
//
// Run: ./run 266

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::c_void;

    unsafe extern "C" {
        unsafe fn arc4random_buf(buffer: *mut c_void, length: usize);
        safe fn arc4random_uniform(upper_bound: u32) -> u32;
    }

    fn random_bytes<const N: usize>() -> [u8; N] {
        let mut bytes = [0; N];
        // SAFETY: bytes is writable for N bytes.
        unsafe { arc4random_buf(bytes.as_mut_ptr().cast(), N) };
        bytes
    }

    fn password(length: usize) -> String {
        const CHARACTERS: &[u8] = b"abcdefghijkmnopqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789";
        (0..length).map(|_| CHARACTERS[arc4random_uniform(CHARACTERS.len() as u32) as usize] as char).collect()
    }

    pub fn main() {
        let key: [u8; 16] = random_bytes();
        println!("key: {}", key.iter().map(|b| format!("{b:02x}")).collect::<String>());
        println!("u64: {}", u64::from_ne_bytes(random_bytes()));
        println!("password: {}", password(16));

        // Six thousand dice rolls: about a thousand of each.
        let mut counts = [0; 6];
        for _ in 0..6000 {
            counts[arc4random_uniform(6) as usize] += 1;
        }
        println!("dice: {counts:?}");

        // Shuffling (Fisher-Yates): swap each position with a random earlier
        // one.
        let mut cards: Vec<u32> = (1..=10).collect();
        for i in (1..cards.len()).rev() {
            let j = arc4random_uniform(i as u32 + 1) as usize;
            cards.swap(i, j);
        }
        println!("shuffled: {cards:?}");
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

// TRY IT: generate a random UUID (version 4): 16 random bytes, then set the
// high 4 bits of byte 6 to 0100 and the high 2 bits of byte 8 to 10.
