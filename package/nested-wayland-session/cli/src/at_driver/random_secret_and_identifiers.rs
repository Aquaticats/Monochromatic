//! Random secrets,
//! session identifiers,
//! and the two small encodings the WebSocket handshake needs.
//!
//! The AT Driver endpoint gates every connection on a per-session secret and returns a UUID
//! for each session,
//! so both come from the kernel's random source.
//! The WebSocket opening handshake needs SHA-1 and base64 for `Sec-WebSocket-Accept`;
//! both are implemented here so this crate needs no new dependency.

/// Error context and the result channel.
use anyhow::{
    Result,
    bail,
};
/// The shared lazy error-text helper avoids a closure on the failing arm.
use crate::lazy_error_text::with_message;

/// How many random bytes a session secret holds.
///
/// What:
///      `const SECRET_BYTES: usize = 16;`.
///  `usize` addresses memory on this platform (the siblings are `u32` and `u64`).
/// Why:
///      Sixteen random bytes give 128 bits and become 32 hexadecimal characters in the URL path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECRET_BYTES = 16;
/// ```
const SECRET_BYTES: usize = 16;

/// How many random bytes a UUID v4 holds.
///
/// What:
///      `const UUID_BYTES: usize = 16;`.
/// Why:
///      RFC 9562 defines a UUID as 128 bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UUID_BYTES = 16;
/// ```
const UUID_BYTES: usize = 16;

/// Lowercase hexadecimal digits used by secrets and UUIDs.
///
/// What:
///      `const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";`.
///  A byte array borrowed for the whole program.
/// Why:
///       Secrets and UUID strings are lowercase hexadecimal,
///  matching RFC 9562's string representation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEX_DIGITS = "0123456789abcdef";
/// ```
const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

/// The base64 alphabet for standard padded encoding.
///
/// What:
///      `const BASE64_ALPHABET: &[u8; 64] = b"ABC...";`.
/// Why:
///       `Sec-WebSocket-Accept` is base64 of a SHA-1 digest as RFC 6455 specifies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BASE64_ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
/// ```
const BASE64_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Reads `length` bytes from the kernel random source.
///
/// What:
///      `fn random_bytes(length: usize) -> Result<Vec<u8>>`.
///  Loops over `getrandom(2)` until the whole buffer is filled.
/// Why:
///      Secrets and session identifiers must be unpredictable to another local process.
///
/// # Errors
///
/// Fails when the kernel refuses the random-byte call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function randomBytes(length: number): Buffer { return crypto.randomBytes(length); }
/// ```
fn random_bytes(length: usize) -> Result<Vec<u8>> {
    let mut buffer: Vec<u8> = vec![0_u8; length];
    let mut filled: usize = 0;
    while filled < length {
        let remaining = length - filled;
        // What: `getrandom` writes into the buffer tail through a raw pointer.
        // Why: The bytes stay inside this process and never enter a predictable PRNG.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const written = libc.getrandom(buffer.subarray(filled), 0);
        // ```
        let result = unsafe {
            libc::getrandom(
                buffer[filled..].as_mut_ptr().cast::<libc::c_void>(),
                remaining,
                0,
            )
        };
        if result < 0 {
            let error = std::io::Error::last_os_error();
            if error.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            return match with_message(
                Err::<usize, std::io::Error>(error),
                format_args!("reading {length} random bytes from the kernel"),
            ) {
                Ok(count) => {
                    filled += count;
                    continue;
                }
                Err(anyhow_error) => Err(anyhow_error),
            };
        }
        // What: `usize::try_from(result)` narrows the signed count to a buffer index.
        // Why: A negative count was handled above; an impossible overflow is reported.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const count = Number(result);
        // ```
        let count = match usize::try_from(result) {
            Ok(value) => value,
            Err(_) => bail!("the kernel reported an invalid random byte count: {result}"),
        };
        filled += count;
    }
    return Ok(buffer);
}

/// Encodes bytes as lowercase hexadecimal.
///
/// What:
///      `fn encode_hex(bytes: &[u8]) -> String`.
/// Why:
///      Secrets and UUIDs in URLs need only URL-safe characters with no escaping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const encodeHex = (bytes: Uint8Array) => [...bytes].map(b => b.toString(16).padStart(2, "0")).join("");
/// ```
fn encode_hex(bytes: &[u8]) -> String {
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        encoded.push(char::from(HEX_DIGITS[usize::from(byte >> 4)]));
        encoded.push(char::from(HEX_DIGITS[usize::from(byte & 0x0f)]));
    }
    return encoded;
}

/// Generates one random session secret in URL-safe hexadecimal.
///
/// What:
///      `pub fn random_secret() -> Result<String>`.
/// Why:
///      Every session URL carries its own secret so a stale or guessed URL is refused.
///
/// # Errors
///
/// Fails when the kernel random-byte call fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const randomSecret = () => randomBytes(16).toString("hex");
/// ```
pub fn random_secret() -> Result<String> {
    let bytes = random_bytes(SECRET_BYTES)?;
    return Ok(encode_hex(&bytes));
}

/// Compares two secrets without stopping at the first differing byte.
///
/// What:
///      `pub fn constant_time_equal(left: &str, right: &str) -> bool`.
/// Why:
///      A byte-by-byte early exit would let a local process learn the secret one byte at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function constantTimeEqual(a: string, b: string): boolean {
///   if (a.length !== b.length) return false;
///   let diff = 0; for (let i = 0; i < a.length; i += 1) diff |= a.charCodeAt(i) ^ b.charCodeAt(i);
///   return diff === 0;
/// }
/// ```
pub fn constant_time_equal(
    left: &str,
    right: &str,
) -> bool {
    let left_bytes = left.as_bytes();
    let right_bytes = right.as_bytes();
    if left_bytes.len() != right_bytes.len() {
        return false;
    }
    let mut difference: u8 = 0;
    for index in 0..left_bytes.len() {
        difference |= left_bytes[index] ^ right_bytes[index];
    }
    return difference == 0;
}

/// Generates a random UUID version 4 string.
///
/// What:
///      `pub fn random_session_id() -> Result<String>`.
///  Eight,
///  four,
///  four,
///  four,
///  and twelve lowercase hexadecimal digits separated by hyphens,
///  with version 4 and the RFC 9562 variant bits set.
/// Why:
///      `session.new` returns `sessionId` as a UUID string in the draft.
///
/// # Errors
///
/// Fails when the kernel random-byte call fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const randomSessionId = () => crypto.randomUUID();
/// ```
pub fn random_session_id() -> Result<String> {
    let mut bytes = random_bytes(UUID_BYTES)?;
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex = encode_hex(&bytes);
    return Ok(format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32],
    ));
}

/// Computes a SHA-1 digest.
///
/// What:
///      `pub fn sha1(input: &[u8]) -> [u8; 20]`.
///  Used only for the WebSocket opening-handshake accept value,
///  never for security decisions.
/// Why:
///      RFC 6455 defines `Sec-WebSocket-Accept` as base64 of SHA-1 of the client key and GUID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sha1 = (input: Uint8Array) => new Uint8Array(createHash("sha1").update(input).digest());
/// ```
pub fn sha1(input: &[u8]) -> [u8; 20] {
    let mut h0: u32 = 0x6745_2301;
    let mut h1: u32 = 0xefcd_ab89;
    let mut h2: u32 = 0x98ba_dcfe;
    let mut h3: u32 = 0x1032_5476;
    let mut h4: u32 = 0xc3d2_e1f0;

    // What: One zero byte marks the padding, then the bit length is appended big-endian.
    // Why: SHA-1 pads the message to a multiple of 64 bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const padded = new Uint8Array(((input.length + 9 + 63) & ~63));
    // padded.set(input); padded[input.length] = 0x80;
    // ```
    let mut padded: Vec<u8> = Vec::with_capacity(input.len() + 72);
    padded.extend_from_slice(input);
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    let bit_length = (input.len() as u64).wrapping_mul(8);
    padded.extend_from_slice(&bit_length.to_be_bytes());

    for block in padded.as_chunks::<64>().0 {
        let mut words: [u32; 80] = [0; 80];
        for (index, word) in words.iter_mut().take(16).enumerate() {
            let offset = index * 4;
            *word = u32::from_be_bytes([
                block[offset],
                block[offset + 1],
                block[offset + 2],
                block[offset + 3],
            ]);
        }
        for index in 16..80 {
            words[index] = (words[index - 3] ^ words[index - 8] ^ words[index - 14] ^ words[index - 16])
                .rotate_left(1);
        }
        let mut a = h0;
        let mut b = h1;
        let mut c = h2;
        let mut d = h3;
        let mut e = h4;
        for (index, word) in words.iter().enumerate() {
            let (f, k) = if index < 20 {
                ((b & c) | ((!b) & d), 0x5a82_7999_u32)
            } else if index < 40 {
                (b ^ c ^ d, 0x6ed9_eba1_u32)
            } else if index < 60 {
                ((b & c) | (b & d) | (c & d), 0x8f1b_bcdc_u32)
            } else {
                (b ^ c ^ d, 0xca62_c1d6_u32)
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(*word);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }

    let mut digest: [u8; 20] = [0; 20];
    digest[0..4].copy_from_slice(&h0.to_be_bytes());
    digest[4..8].copy_from_slice(&h1.to_be_bytes());
    digest[8..12].copy_from_slice(&h2.to_be_bytes());
    digest[12..16].copy_from_slice(&h3.to_be_bytes());
    digest[16..20].copy_from_slice(&h4.to_be_bytes());
    return digest;
}

/// Encodes bytes as standard padded base64.
///
/// What:
///      `pub fn base64_encode(input: &[u8]) -> String`.
/// Why:
///      `Sec-WebSocket-Accept` is base64 text as RFC 6455 specifies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const base64Encode = (input: Uint8Array) => Buffer.from(input).toString("base64");
/// ```
pub fn base64_encode(input: &[u8]) -> String {
    let mut encoded = String::with_capacity(input.len().div_ceil(3) * 4);
    let mut index = 0;
    while index < input.len() {
        let first = u32::from(input[index]);
        let second = if index + 1 < input.len() {
            u32::from(input[index + 1])
        } else {
            0
        };
        let third = if index + 2 < input.len() {
            u32::from(input[index + 2])
        } else {
            0
        };
        let combined = (first << 16) | (second << 8) | third;
        let remaining = input.len() - index;
        encoded.push(char::from(BASE64_ALPHABET[((combined >> 18) & 0x3f) as usize]));
        encoded.push(char::from(BASE64_ALPHABET[((combined >> 12) & 0x3f) as usize]));
        if remaining > 1 {
            encoded.push(char::from(BASE64_ALPHABET[((combined >> 6) & 0x3f) as usize]));
        } else {
            encoded.push('=');
        }
        if remaining > 2 {
            encoded.push(char::from(BASE64_ALPHABET[(combined & 0x3f) as usize]));
        } else {
            encoded.push('=');
        }
        index += 3;
    }
    return encoded;
}

/// Unit tests for the handshake encodings and random identifiers.
#[cfg(test)]
#[path = "random_secret_and_identifiers_tests.rs"]
mod tests;
