//! What:
//!  A small SHA-256 implementation for image tag inputs.
//! Why:
//!  The captured base-image tag hashes the Containerfile and build arguments with SHA-256,
//!  and this sidecar's manifest has no digest crate.
//!  The implementation is standard FIPS 180-4 and is checked against the committed tag vectors and fixture digests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { createHash } from 'node:crypto';
//! const digest = createHash('sha256').update(text).digest('hex');
//! ```

/// Round constants of SHA-256:
/// the first 32 bits of the fractional parts of the cube roots of the first 64 primes.
const ROUND_CONSTANTS: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// Initial hash values:
/// the first 32 bits of the fractional parts of the square roots of the first eight primes.
const INITIAL_HASH: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

/// Lower-case hexadecimal digits used to spell each digest byte.
const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

/// Digest one byte slice with SHA-256.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const digest = createHash('sha256').update(bytes).digest();
/// ```
pub fn sha256_digest(input: &[u8]) -> [u8; 32] {
    // Work buffer with the message, the 0x80 marker, zero padding and the 64-bit length.
    let mut message: Vec<u8> = Vec::with_capacity(input.len() + 72);
    message.extend_from_slice(input);
    // Length in bits, before padding, as the final eight big-endian bytes.
    let bit_length: u64 = (input.len() as u64).wrapping_mul(8);
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_length.to_be_bytes());

    // The eight working hash words after every block has been folded in.
    let mut hash: [u32; 8] = INITIAL_HASH;
    for chunk in message.as_chunks::<64>().0 {
        // The 64-word message schedule of this block.
        let mut words: [u32; 64] = [0; 64];
        for (index, bytes) in chunk.as_chunks::<4>().0.iter().enumerate() {
            words[index] = u32::from_be_bytes(*bytes);
        }
        for index in 16..64 {
            let earlier_15: u32 = words[index - 15];
            let earlier_2: u32 = words[index - 2];
            let small_sigma_0: u32 =
                earlier_15.rotate_right(7) ^ earlier_15.rotate_right(18) ^ (earlier_15 >> 3);
            let small_sigma_1: u32 =
                earlier_2.rotate_right(17) ^ earlier_2.rotate_right(19) ^ (earlier_2 >> 10);
            words[index] = words[index - 16]
                .wrapping_add(small_sigma_0)
                .wrapping_add(words[index - 7])
                .wrapping_add(small_sigma_1);
        }

        // The eight state words of this block before the compression rounds.
        let mut a: u32 = hash[0];
        let mut b: u32 = hash[1];
        let mut c: u32 = hash[2];
        let mut d: u32 = hash[3];
        let mut e: u32 = hash[4];
        let mut f: u32 = hash[5];
        let mut g: u32 = hash[6];
        let mut h: u32 = hash[7];
        for index in 0..64 {
            let big_sigma_1: u32 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choice: u32 = (e & f) ^ ((!e) & g);
            let temp_1: u32 = h
                .wrapping_add(big_sigma_1)
                .wrapping_add(choice)
                .wrapping_add(ROUND_CONSTANTS[index])
                .wrapping_add(words[index]);
            let big_sigma_0: u32 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let majority: u32 = (a & b) ^ (a & c) ^ (b & c);
            let temp_2: u32 = big_sigma_0.wrapping_add(majority);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp_1);
            d = c;
            c = b;
            b = a;
            a = temp_1.wrapping_add(temp_2);
        }
        hash[0] = hash[0].wrapping_add(a);
        hash[1] = hash[1].wrapping_add(b);
        hash[2] = hash[2].wrapping_add(c);
        hash[3] = hash[3].wrapping_add(d);
        hash[4] = hash[4].wrapping_add(e);
        hash[5] = hash[5].wrapping_add(f);
        hash[6] = hash[6].wrapping_add(g);
        hash[7] = hash[7].wrapping_add(h);
    }

    // Digest bytes in network order, as Node's digest() returns them.
    let mut digest: [u8; 32] = [0; 32];
    for (index, word) in hash.iter().enumerate() {
        let bytes: [u8; 4] = word.to_be_bytes();
        let base: usize = index * 4;
        digest[base..base + 4].copy_from_slice(&bytes);
    }
    return digest;
}

/// Lower-case hexadecimal SHA-256 digest of a byte slice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hex = createHash('sha256').update(bytes).digest('hex');
/// ```
pub fn sha256_hex(input: &[u8]) -> String {
    let digest: [u8; 32] = sha256_digest(input);
    // The 64-character hexadecimal result.
    let mut text: String = String::with_capacity(64);
    for byte in digest {
        text.push(HEX_DIGITS[(byte >> 4) as usize] as char);
        text.push(HEX_DIGITS[(byte & 0x0f) as usize] as char);
    }
    return text;
}
