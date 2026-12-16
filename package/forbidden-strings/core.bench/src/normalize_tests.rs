//! Tests for the dialect normalizer.

use super::normalize;

/// Non-ASCII characters survive normalization unchanged.
///
/// What:
///  normalizes a pattern carrying `é`.
///  Why:
///  the scan rewrite pushed each byte through `as char`,
///  turning the UTF-8 pair into two Latin-1 letters.
#[test]
fn non_ascii_characters_survive_normalization() {
    assert_eq!(normalize("caf\u{00e9}"), "caf\u{00e9}");
}
