//! Controls for version resource helpers and wide-text decoding.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// The first translation pair is read from four little-endian bytes.
#[test]
fn first_translation_pair_is_read_little_endian() {
    let bytes: [u8; 8] = [0x09, 0x04, 0xB0, 0x04, 0x09, 0x04, 0xE4, 0x04];
    let chosen: Option<(u16, u16)> = choose_translation(&bytes);
    assert_eq!(chosen, Some((0x0409, 0x04B0)));
}

/// A translation table shorter than one pair chooses nothing.
#[test]
fn short_translation_table_chooses_nothing() {
    assert_eq!(choose_translation(&[0x09, 0x04, 0xB0]), None);
    assert_eq!(choose_translation(&[]), None);
}

/// The product-name query uses uppercase four-digit hex for both numbers.
#[test]
fn product_name_query_uses_uppercase_hex() {
    assert_eq!(
        product_name_query(0x0409, 0x04B0),
        "\\StringFileInfo\\040904B0\\ProductName"
    );
}

/// Wide units stop at the first zero and decode non-ASCII characters.
#[test]
fn wide_units_stop_at_zero_and_decode_text() {
    let units: [u16; 5] = [b'C' as u16, 0x00E9, 0, b'X' as u16, 0];
    assert_eq!(string_from_wide_units(&units), "Cé");
    assert_eq!(string_from_wide_units(&[]), "");
}

/// An unpaired surrogate becomes the replacement character instead of failing.
#[test]
fn unpaired_surrogate_is_replaced() {
    let units: [u16; 1] = [0xD800];
    assert_eq!(string_from_wide_units(&units), "\u{FFFD}");
}
