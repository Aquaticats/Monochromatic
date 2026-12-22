//! Controls for forming the uppercase hex member tag of a catalog lookup.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// Bytes become two uppercase hex digits each.
#[test]
fn bytes_become_uppercase_hex() {
    let hash: [u8; 3] = [0x0A, 0xFF, 0x10];
    assert_eq!(catalog_member_tag(&hash), "0AFF10");
}

/// An empty hash gives an empty tag.
#[test]
fn empty_hash_gives_empty_tag() {
    assert_eq!(catalog_member_tag(&[]), "");
}
