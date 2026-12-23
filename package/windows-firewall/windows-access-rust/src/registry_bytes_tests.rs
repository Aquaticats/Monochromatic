//! Controls for converting raw registry value bytes into a number or text.

/// What:
///     `use super::*;` pulls every name of `registry_bytes.rs` into this test module,
///     including the functions `dword_from_bytes` and `wide_text_from_bytes` and any private helper.
/// Why:
///     The controls below decode raw registry value bytes through both readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as registryBytes from './registry_bytes.ts';
/// ```
use super::*;

/// Four little-endian bytes become one unsigned DWORD.
#[test]
fn dword_is_read_little_endian() {
    // What:     `&[4, 0, 0, 0]` lends a four-byte slice, low byte first;
    //           `.expect("...")` unwraps the `Result` into the number,
    //           panicking with the message on an error.
    // Why:      `RegQueryValueExW` returns DWORDs as those same little-endian bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = dwordFromBytes(new Uint8Array([4, 0, 0, 0])); // throws on failure
    // assert.equal(value, 4);
    // ```
    let value: u32 = dword_from_bytes(&[4, 0, 0, 0]).expect("four bytes are a DWORD");
    assert_eq!(value, 4);
    // `u32::MAX` is the largest unsigned 32-bit value, `0xFFFFFFFF`.
    let large: u32 = dword_from_bytes(&[0xFF, 0xFF, 0xFF, 0xFF]).expect("four bytes are a DWORD");
    assert_eq!(large, u32::MAX);
}

/// A DWORD with the wrong byte count is refused with the count in the message.
#[test]
fn wrong_dword_length_is_refused() {
    // `.expect_err("...")` is the mirror of `.expect`: it unwraps the `Err` value
    // and panics if the call returned `Ok`.
    let error: AccessError = dword_from_bytes(&[1, 2, 3]).expect_err("three bytes are not a DWORD");
    assert!(error.message().contains("3"));
    assert!(error.operation().contains("DWORD"));
}

/// UTF-16 little-endian bytes become text up to the zero unit.
#[test]
fn wide_text_is_read_little_endian() {
    // `Vec::new()` starts an empty growable byte list on the heap.
    let mut bytes: Vec<u8> = Vec::new();
    // What:     `b'C' as u16` turns the byte literal `b'C'` (the ASCII code 67) into a 16-bit code unit;
    //           `unit.to_le_bytes()` splits a unit into its two little-endian bytes;
    //           `bytes.push(byte)` appends each byte to the list.
    // Why:      This builds the exact bytes a `REG_SZ` registry value holds for `C:é`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = new Uint8Array([...'C:é'].flatMap((c) => toUtf16LE(c.codePointAt(0))));
    // ```
    for unit in [b'C' as u16, b':' as u16, 0x00E9, 0] {
        for byte in unit.to_le_bytes() {
            bytes.push(byte);
        }
    }
    // `&bytes` lends the list as a byte slice to the decoder.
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
