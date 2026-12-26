//! Render the SHA-256 of the serialized campaign inputs as lowercase hexadecimal.
//! The record reader and the TypeScript producer must agree on every byte of the key.

/// Import the SHA-256 hasher and its `Digest` methods.
use sha2::{
    Digest,
    Sha256,
};
/// Import the `write!` formatting trait for hexadecimal digits.
use std::fmt::Write as _;

/// Match Node's hex digest for the exact JSON bytes that identify a campaign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHash('sha256').update(bytes).digest('hex');
/// ```
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut encoded = String::new();
    for byte in Sha256::digest(bytes) {
        write!(&mut encoded, "{byte:02x}").expect("writing hexadecimal to a string");
    }
    return encoded;
}
