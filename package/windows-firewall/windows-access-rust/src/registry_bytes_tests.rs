//! Controls for converting raw registry value bytes into a number or text.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// Four little-endian bytes become one unsigned DWORD.
#[test]
fn dword_is_read_little_endian() {
    let value: u32 = dword_from_bytes(&[4, 0, 0, 0]).expect("four bytes are a DWORD");
    assert_eq!(value, 4);
    let large: u32 = dword_from_bytes(&[0xFF, 0xFF, 0xFF, 0xFF]).expect("four bytes are a DWORD");
    assert_eq!(large, u32::MAX);
}

/// A DWORD with the wrong byte count is refused with the count in the message.
#[test]
fn wrong_dword_length_is_refused() {
    let error: AccessError = dword_from_bytes(&[1, 2, 3]).expect_err("three bytes are not a DWORD");
    assert!(error.message().contains("3"));
    assert!(error.operation().contains("DWORD"));
}

/// UTF-16 little-endian bytes become text up to the zero unit.
#[test]
fn wide_text_is_read_little_endian() {
    let mut bytes: Vec<u8> = Vec::new();
    for unit in [b'C' as u16, b':' as u16, 0x00E9, 0] {
        for byte in unit.to_le_bytes() {
            bytes.push(byte);
        }
    }
    let text: String = wide_text_from_bytes(&bytes).expect("even bytes are text");
    assert_eq!(text, "C:é");
}

/// An odd byte count is refused.
#[test]
fn odd_wide_length_is_refused() {
    let error: AccessError = wide_text_from_bytes(&[1, 2, 3]).expect_err("odd bytes are not text");
    assert!(error.message().contains("3"));
    assert!(error.operation().contains("string"));
}
