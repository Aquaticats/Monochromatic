//! What:
//!  One path's hexadecimal bytes as the record spells them.
//! Why:
//!  The slot path is stored in lowercase hexadecimal of even length,
//!  and the parse reads it through this one decoder.

use super::origin_cleanup_refusal::{
    CleanupRefusal,
    not_canonical,
};

/// One path's hexadecimal bytes decoded,
/// refused when the spelling is not lowercase hexadecimal of even length.
pub(super) fn hexadecimal(text: &str) -> Result<Vec<u8>, CleanupRefusal> {
    if !text.len().is_multiple_of(2) {
        return Err(not_canonical("slotPath", text));
    }
    let mut bytes: Vec<u8> = Vec::with_capacity(text.len() / 2);
    let digits: Vec<char> = text.chars().collect();
    for pair in digits.chunks(2) {
        let mut value: u8 = 0;
        for digit in pair {
            let Some(nibble) = digit.to_digit(16) else {
                return Err(not_canonical("slotPath", text));
            };
            value = (value << 4) | (nibble as u8);
        }
        bytes.push(value);
    }
    return Ok(bytes);
}
