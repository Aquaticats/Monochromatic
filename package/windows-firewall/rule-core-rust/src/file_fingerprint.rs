//! What:
//!     A small fingerprint of one program file's bytes.
//! Why:
//!     The console and the raised part compare the wfwc-svc.exe fingerprint so no other program can swap it,
//!     and the service compares the staged and active service program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type FileFingerprint = { length: number; hash: bigint };
//! export function fingerprintBytes(bytes: Uint8Array): FileFingerprint
//! ```

/// What:
///     `Path` borrows the program file whose bytes are fingerprinted.
/// Why:
///     Reading the fingerprint takes one path without changing the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;

/// What:
///     `Deserialize, Serialize` turn the fingerprint into JSON and read it back.
/// Why:
///     The fingerprint crosses to the raised part and lives in the takeover record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `FNV_OFFSET_BASIS` is the starting value of the 64-bit FNV-1a hash.
///     `u64` holds every bit without a sign;
///     its sibling `u128` would double the stored size.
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
///     Its sibling is a bare hash,
///     which could not tell two same-hash files of different lengths apart.
/// Why:
///     Comparing the length and hash catches a changed service program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileFingerprint = { length: number; hash: bigint };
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
/// function fingerprintBytes(bytes: Uint8Array): FileFingerprint {
///   let hash = FNV_OFFSET_BASIS;
///   for (const byte of bytes) { hash ^= BigInt(byte); hash = (hash * FNV_PRIME) & ((1n << 64n) - 1n); }
///   return { length: bytes.length, hash };
/// }
/// ```
pub fn fingerprint_bytes(bytes: &[u8]) -> FileFingerprint {
    // `FNV_OFFSET_BASIS` starts the hash before any byte is mixed in.
    let mut hash: u64 = FNV_OFFSET_BASIS;
    for byte in bytes {
        // `u64::from(*byte)` widens the borrowed byte to mix it into the hash.
        hash ^= u64::from(*byte);
        // `wrapping_mul` keeps the low 64 bits without overflow panics.
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    // `as u64` gives the length in the same width as the hash.
    let length: u64 = bytes.len() as u64;
    // `FileFingerprint { ... }` is the function's tail expression, so Rust returns it.
    return FileFingerprint {
        length,
        hash,
    };
}

/// What:
///     `fingerprint_file` reads one file and returns its fingerprint.
/// Why:
///     The active service program and the staged or shipped program are compared by bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fingerprintFile(path: string): FileFingerprint {
///   return fingerprintBytes(fs.readFileSync(path));
/// }
/// ```
pub fn fingerprint_file(path: &Path) -> Result<FileFingerprint, String> {
    // `std::fs::read` returns the whole file bytes or an operating system error.
    let bytes: Vec<u8> = std::fs::read(path)
        .map_err(|error| return format!("cannot read {}: {error}", path.display()))?;
    // `Ok(...)` wraps the fingerprint as the success result.
    return Ok(fingerprint_bytes(bytes.as_slice()));
}

/// What:
///     `mod tests` declares the sidecar fingerprint controls.
/// Why:
///     The hash is pure and tested on Linux.
///     Its sibling file is the test module named below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `file_fingerprint_tests.rs` beside `file_fingerprint.rs`.
/// ```
#[cfg(test)]
#[path = "file_fingerprint_tests.rs"]
mod tests;
