//! Check the digest spelling used for locked downloads and cached archives.

/// Compare the public byte encoder with an independently assembled alphabet.
use super::hash::{
    hex_of_digest,
    sha256_hex,
};

/// Split a byte into the two indices of its digits.
const LOW_NIBBLE: u8 = 0x0f;

#[test]
fn each_byte_has_two_lowercase_digits_in_lock_order() {
    let alphabet = b"0123456789abcdef";
    let bytes: Vec<u8> = (u8::MIN..=u8::MAX).collect();
    let mut expected = String::new();
    for byte in &bytes {
        expected.push(char::from(alphabet[usize::from(byte >> 4)]));
        expected.push(char::from(alphabet[usize::from(byte & LOW_NIBBLE)]));
    }
    assert_eq!(hex_of_digest(&bytes), expected);
    assert_eq!(hex_of_digest(&[]), "");
}

#[test]
fn the_empty_archive_keeps_its_published_sha256() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}
