//! Controls for version resource helpers and wide-text decoding.

/// What:
///     `use super::*;` pulls every name of `version_value.rs` into this test module,
///     including the functions `choose_translation`,
///     `product_name_query` and `string_from_wide_units`,
///     and any private helper.
/// Why:
///     The controls below cover the translation table,
///     the product name query and wide-text decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as versionValue from './version_value.ts';
/// ```
use super::*;

/// The first translation pair is read from four little-endian bytes.
#[test]
fn first_translation_pair_is_read_little_endian() {
    // What:     `[0x09, 0x04, ...]` is a fixed eight-byte array: two little-endian `u16` pairs
    //           (language `0x0409`, code page `0x04B0`);
    //           `Option<(u16, u16)>` is either one pair or nothing.
    // Why:      A version resource starts with the translation table these bytes spell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = chooseTranslation(new Uint8Array([0x09, 0x04, 0xB0, 0x04, 0x09, 0x04, 0xE4, 0x04]));
    // assert.deepEqual(chosen, [0x0409, 0x04B0]);
    // ```
    let bytes: [u8; 8] = [0x09, 0x04, 0xB0, 0x04, 0x09, 0x04, 0xE4, 0x04];
    let chosen: Option<(u16, u16)> = choose_translation(&bytes);
    // `Some((0x0409, 0x04B0))` is the present `Option` variant wrapping that pair.
    assert_eq!(chosen, Some((0x0409, 0x04B0)));
}

/// A translation table shorter than one pair chooses nothing.
#[test]
fn short_translation_table_chooses_nothing() {
    // `None` is the absent `Option` variant; `&[]` is an empty slice.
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
    // `b'C' as u16` is the ASCII byte turned into a 16-bit unit; `0` ends the text,
    // so the `X` after it must not appear in the answer.
    let units: [u16; 5] = [b'C' as u16, 0x00E9, 0, b'X' as u16, 0];
    assert_eq!(string_from_wide_units(&units), "Cé");
    assert_eq!(string_from_wide_units(&[]), "");
}

/// An unpaired surrogate becomes the replacement character instead of failing.
#[test]
fn unpaired_surrogate_is_replaced() {
    // `0xD800` is a lone high surrogate, which is not a character;
    // `\u{FFFD}` is the replacement character the decoder writes for it.
    let units: [u16; 1] = [0xD800];
    assert_eq!(string_from_wide_units(&units), "\u{FFFD}");
}
