//! What:
//!     Lower-case hexadecimal text of digest bytes.
//! Why:
//!     Each file's digest and the recipe's digest print as two hex digits per byte.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // hex.ts
//! export const hexOf = (bytes: Uint8Array) => [...bytes].map((b) => b.toString(16).padStart(2, '0')).join('');
//! ```

/// What:
///     `fn hex_of` turns bytes into lower-case hexadecimal text.
///     The sibling of `base64` spelling,
///     which `sha2` does not print by itself.
/// Why:
///     The plan keeps 32 lower-case hex characters of each digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hexOf(bytes: Uint8Array): string
/// ```
pub(crate) fn hex_of(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        text.push_str(format!("{byte:02x}").as_str());
    }
    return text;
}
