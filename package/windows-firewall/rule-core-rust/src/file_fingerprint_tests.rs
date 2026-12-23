//! Controls for the SHA-256 file fingerprint that proves a program is the one checked.

/// What:
///     `crate::file_fingerprint::FileFingerprint` is a file's byte length and SHA-256 digest,
///     and `fingerprint_bytes` computes it from bytes.
/// Why:
///     The controls compute fingerprints from test bytes and read the stored length and digest,
///     then check the JSON form round-trips.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileFingerprint, fingerprintBytes } from './file_fingerprint.ts';
/// ```
use crate::file_fingerprint::{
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

/// The digest is the standard SHA-256 value.
#[test]
fn fingerprint_matches_the_sha256_vector_for_abc() {
    let expected: [u8; 32] = [
        0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae, 0x22,
        0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61, 0xf2, 0x00,
        0x15, 0xad,
    ];
    assert_eq!(fingerprint_bytes(b"abc").hash, expected);
    assert_eq!(fingerprint_bytes(b"").length, 0);
    assert_ne!(fingerprint_bytes(b"").hash, [0; 32]);
}

/// An old numeric FNV fingerprint in a record is refused rather than read as SHA-256.
#[test]
fn old_numeric_fingerprint_json_is_refused() {
    let old: Result<FileFingerprint, _> = serde_json::from_str(r#"{"length":11,"hash":123456789}"#);
    assert!(old.is_err());
    let current: FileFingerprint = fingerprint_bytes(b"abc");
    let text: String = serde_json::to_string(&current).expect("fingerprint JSON");
    let round_trip: FileFingerprint = serde_json::from_str(text.as_str()).expect("round trip");
    assert_eq!(round_trip, current);
}
