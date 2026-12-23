//! What:
//!     A small file fingerprint taken over one program file's bytes.
//! Why:
//!     The takeover end checks that the program the service runs is the one it staged,
//!     not an older program left at the same path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type FileFingerprint = { length: number; hash: number };
//! export function fingerprintFile(path: string): FileFingerprint
//! ```

/// What:
///     `Path` borrows the program file whose bytes are fingerprinted.
/// Why:
///     The fingerprint reads one path without changing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;

/// What:
///     `Deserialize, Serialize` turn the fingerprint into journal JSON and read it back.
/// Why:
///     The fingerprint lives in the journal across a killed takeover or restart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Deserialize, Serialize } from 'serde';
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `FNV_OFFSET_BASIS` is the starting value of the 64-bit FNV-1a hash.
/// Why:
///     One deterministic number identifies a file's bytes without another crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FNV_OFFSET_BASIS = 0xcbf29ce484222325n;
/// ```
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
/// What:
///     `FNV_PRIME` is the multiplier of the 64-bit FNV-1a hash.
/// Why:
///     The prime mixes every byte into the file fingerprint.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FNV_PRIME = 0x100000001b3n;
/// ```
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// What:
///     `FileFingerprint` holds one file's byte length and 64-bit FNV-1a hash.
/// Why:
///     The final takeover check compares the active service program with the staged program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileFingerprint = { length: number; hash: number };
/// ```
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct FileFingerprint {
    /// The file's byte length.
    pub length: u64,
    /// The 64-bit FNV-1a hash of the file's bytes.
    pub hash: u64,
}

/// What:
///     `fingerprint_bytes` computes the fingerprint of one byte slice.
/// Why:
///     File and pure tests share one hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fingerprintBytes(bytes: Uint8Array): FileFingerprint
/// ```
pub fn fingerprint_bytes(bytes: &[u8]) -> FileFingerprint {
    let mut hash: u64 = FNV_OFFSET_BASIS;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    return FileFingerprint {
        length: bytes.len() as u64,
        hash,
    };
}

/// What:
///     `fingerprint_file` reads one file and returns its fingerprint.
/// Why:
///     The active service program and the staged program are compared by bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fingerprintFile(path: string): FileFingerprint
/// ```
pub fn fingerprint_file(path: &Path) -> Result<FileFingerprint, String> {
    let bytes: Vec<u8> = std::fs::read(path)
        .map_err(|error| return format!("cannot read {}: {error}", path.display()))?;
    return Ok(fingerprint_bytes(bytes.as_slice()));
}

/// What:
///     `mod tests` declares the sidecar fingerprint controls.
/// Why:
///     The hash is pure and tested on Linux.
#[cfg(test)]
#[path = "takeover_fingerprint_tests.rs"]
mod tests;
