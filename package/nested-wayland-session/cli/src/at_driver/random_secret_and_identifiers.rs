//! Random session secrets and identifiers for the AT Driver endpoint.
//!
//! The endpoint gates every connection on a per-session secret and returns a UUID for each session,
//! so both take their bytes from the operating system's random source through `getrandom`.

/// The shared lazy error-text helper avoids a closure on the failing arm.
use crate::lazy_error_text::with_message;
/// Error results for the random helpers.
use anyhow::Result;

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

/// Reads `length` bytes from the operating system random source.
///
/// What:
///      `fn random_bytes(length: usize) -> Result<Vec<u8>>`.
///  `usize` is the buffer length (the siblings `u32` and `u64` would need casts for `vec!` and indexing).
/// Why:
///      Secrets and session identifiers must be unpredictable to another local process.
///
/// # Errors
///
/// Fails when `getrandom` refuses the random-byte call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function randomBytes(length: number): Buffer { return crypto.randomBytes(length); }
/// ```
fn random_bytes(length: usize) -> Result<Vec<u8>> {
    let mut buffer: Vec<u8> = vec![0_u8; length];
    // What: `getrandom::fill(&mut buffer)` fills the whole slice from the operating system's random source;
    //       `with_message(..., format_args!(...))?` adds context on failure and propagates the error with `?`.
    // Why: The library owns partial reads and interrupts, so every byte is random without a hand-written syscall loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // getrandom.fill(buffer);
    // ```
    with_message(
        getrandom::fill(&mut buffer),
        format_args!("reading {length} random bytes from the kernel"),
    )?;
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

/// Unit tests for the random identifiers.
#[cfg(test)]
#[path = "random_secret_and_identifiers_tests.rs"]
mod tests;
