//! What:
//!     Forming the uppercase hex member tag a catalog signature lookup needs.
//! Why:
//!     Windows catalog APIs identify a file in a catalog by its uppercase hex hash,
//!     and this formatting has no Windows call so it is tested on Linux.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function catalogMemberTag(hash: Uint8Array): string
//! ```

/// What:
///     `catalog_member_tag` writes each hash byte as two uppercase hex characters.
///     `String` owns the built tag;
///     `&str` could not borrow from a temporary formatted value.
/// Why:
///     `WINTRUST_CATALOG_INFO.pcwszMemberTag` expects this exact uppercase spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function catalogMemberTag(hash: Uint8Array): string {
///   return [...hash].map(b => b.toString(16).padStart(2, "0").toUpperCase()).join("");
/// }
/// ```
pub fn catalog_member_tag(hash: &[u8]) -> String {
    // `String::new()` starts an empty owned buffer for the characters.
    let mut tag: String = String::new();
    for byte in hash {
        // `format!` writes two uppercase hex digits into a temporary owned string.
        let digits: String = format!("{byte:02X}");
        tag.push_str(digits.as_str());
    }
    return tag;
}

/// What:
///     `mod tests` declares the sidecar test module for this file.
/// Why:
///     It keeps the controls in a separate file and out of the shipped library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `catalog_tag_tests.rs` beside `catalog_tag.rs`.
/// ```
#[cfg(test)]
#[path = "catalog_tag_tests.rs"]
mod tests;
