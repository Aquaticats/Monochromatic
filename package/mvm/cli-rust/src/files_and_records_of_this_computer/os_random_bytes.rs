//! What:
//!     Fills sixteen bytes from the operating system's random source for request ids and launch markers.
//! Why:
//!     A UUID request id and an exec marker must be unpredictable and differ between calls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { randomBytes } from 'node:crypto';
//! ```

/// Import the operating system random source.
/// What:
///     `getrandom::fill` fills a slice of bytes from the kernel's random source.
///     Its sibling is `std::fs::File` over `/dev/urandom`,
/// which needs a fallback when the device is absent.
/// Why:
///     The same call serves every platform the program runs on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: crypto.randomBytes(16).
/// ```
use getrandom::fill;

/// The bytes of one UUID or launch marker.
const SIXTEEN_BYTES: usize = 16;

/// Read sixteen random bytes from the operating system.
/// What:
///     `pub(crate) fn sixteen_random_bytes() -> [u8; 16]` fills an array with `getrandom::fill`
///     and falls back to the clock and process number on the one error the call can return.
///     Its sibling is today's `randomUUID` and `randomBytes(16)`.
/// Why:
///     Two callers need the shortest portable way to get sixteen random bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sixteenRandomBytes(): Uint8Array { return crypto.randomBytes(16); }
/// ```
pub(crate) fn sixteen_random_bytes() -> [u8; SIXTEEN_BYTES] {
    // What: the sixteen bytes filled from the kernel.
    // Why:  both callers need exactly this many bytes.
    let mut bytes: [u8; SIXTEEN_BYTES] = [0; SIXTEEN_BYTES];
    if fill(&mut bytes).is_ok() {
        return bytes;
    }
    // What: the clock's nanoseconds mixed with this process's number.
    // Why:  two processes at the same instant still differ when the random source refuses.
    let clock: u128 = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(span) => span.as_nanos(),
        Err(_) => 0,
    };
    let mixed: u128 = clock ^ (u128::from(std::process::id()) << 64);
    bytes.copy_from_slice(&mixed.to_le_bytes());
    return bytes;
}
