//! Controls for forming the uppercase hex member tag of a catalog lookup.

/// What:
///     `use super::*;` pulls `catalog_member_tag` out of the file `catalog_tag.rs` into this test module,
///     its private helpers included.
/// Why:
///     The controls below format byte hashes through the one function this file tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as catalogTag from './catalog_tag.ts';
/// ```
use super::*;

/// Bytes become two uppercase hex digits each.
#[test]
fn bytes_become_uppercase_hex() {
    // What:     `[0x0A, 0xFF, 0x10]` is a fixed three-byte array on the stack;
    //           `&hash` lends it as a byte slice to the formatter.
    // Why:      Three bytes show the leading zero, the letters above 9 and a plain digit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hash = new Uint8Array([0x0a, 0xff, 0x10]);
    // assert.equal(catalogMemberTag(hash), '0AFF10');
    // ```
    let hash: [u8; 3] = [0x0A, 0xFF, 0x10];
    assert_eq!(catalog_member_tag(&hash), "0AFF10");
}

/// An empty hash gives an empty tag.
#[test]
fn empty_hash_gives_empty_tag() {
    // `&[]` lends an empty slice, the zero-length case of the formatter.
    assert_eq!(catalog_member_tag(&[]), "");
}
