//! What:
//!     Turning the raw bytes of a Windows registry value into a number or text.
//! Why:
//!     The registry returns untyped byte buffers,
//!     and these conversions have no Windows call so they are tested on Linux.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function dwordFromBytes(bytes: Uint8Array): number
//! export function wideTextFromBytes(bytes: Uint8Array): string
//! ```

/// What:
///     `crate::error::AccessError` is this crate's one error type.
/// Why:
///     Both conversions return this error value when the bytes have the wrong length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::version_value::string_from_wide_units` decodes UTF-16 units into text.
/// Why:
///     Registry string bytes become code units and then one text value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stringFromWideUnits } from './version_value.ts';
/// ```
use crate::version_value;

/// What:
///     `dword_from_bytes` reads one Windows `REG_DWORD` as a `u32`.
///     `u32` is the width of a DWORD;
///     its siblings `u64` and `usize` are wider and would accept the wrong byte count.
/// Why:
///     The `BootId` registry value is a DWORD stored as four little-endian bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dwordFromBytes(bytes: Uint8Array): number
/// ```
pub fn dword_from_bytes(bytes: &[u8]) -> Result<u32, AccessError> {
    if bytes.len() != 4 {
        // `format!` names the length that arrived so a damaged value is explained.
        return Err(AccessError::new(
            "reading a registry DWORD",
            format!("expected four bytes, got {}", bytes.len()),
        ));
    }
    return Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
}

/// What:
///     `wide_text_from_bytes` reads one Windows `REG_SZ` or `REG_EXPAND_SZ` value,
///     whose bytes are UTF-16 little-endian code units ending at a zero unit.
///     `String` owns the decoded text;
///     `&str` could not borrow from the temporary code units.
/// Why:
///     App Paths values arrive as UTF-16 bytes and are turned into a path string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wideTextFromBytes(bytes: Uint8Array): string
/// ```
pub fn wide_text_from_bytes(bytes: &[u8]) -> Result<String, AccessError> {
    if !bytes.len().is_multiple_of(2) {
        // `format!` names the odd byte count so a damaged value is explained.
        return Err(AccessError::new(
            "reading a registry string",
            format!("expected an even byte count, got {}", bytes.len()),
        ));
    }
    // `as_chunks::<2>()` walks the bytes in UTF-16 code units without copying.
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .copied()
        .map(u16::from_le_bytes)
        .collect();
    return Ok(version_value::string_from_wide_units(&units));
}

/// What:
///     `mod tests` declares `src/registry_bytes_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls read little-endian DWORDs and wide text from raw bytes and refuse wrong and odd lengths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `registry_bytes_tests.rs` beside `registry_bytes.rs`.
/// ```
#[cfg(test)]
#[path = "registry_bytes_tests.rs"]
mod tests;
