//! Tests for the file fingerprint that proves the active service program is the staged one.

/// What:
///     `FileFingerprint` is the byte length and SHA-256 digest of one program file,
///     and `fingerprint_bytes` hashes one byte slice into it.
/// Why:
///     The control hashes equal and one-byte-different inputs and compares the `FileFingerprint`
///     values and the `length` field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileFingerprint, fingerprintBytes } from './takeover_fingerprint.ts';
/// ```
use crate::takeover_fingerprint::{
    FileFingerprint,
    fingerprint_bytes,
};

/// Equal bytes give one fingerprint and one changed byte changes it.
#[test]
fn fingerprint_changes_with_one_byte() {
    let first: FileFingerprint = fingerprint_bytes(b"new program");
    let second: FileFingerprint = fingerprint_bytes(b"new program");
    let changed: FileFingerprint = fingerprint_bytes(b"old program");
    assert_eq!(first, second);
    assert_ne!(first, changed);
    assert_eq!(first.length, 11);
}
