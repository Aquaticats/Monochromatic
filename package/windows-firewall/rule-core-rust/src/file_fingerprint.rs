//! What:
//!     A SHA-256 fingerprint of one program file's bytes.
//! Why:
//!     The console and the raised part compare the wfwc-svc.exe fingerprint so no other program can swap it,
//!     and the service compares the staged and active service program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type FileFingerprint = { length: number; hash: Uint8Array };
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
///     `Digest, Sha256` compute the SHA-256 digest of the program bytes.
/// Why:
///     Whoever can swap the service program could also find another file with the same non-cryptographic hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::{
    Digest,
    Sha256,
};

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
///     `SHA256_BYTES` is the fixed length of a SHA-256 digest.
/// Why:
///     The fingerprint stores the whole digest as one fixed-size byte array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHA256_BYTES = 32;
/// ```
const SHA256_BYTES: usize = 32;

/// What:
///     `FileFingerprint` holds one file's byte length and SHA-256 digest.
///     Its sibling is a bare hash,
///     which could not tell two same-hash files of different lengths apart.
/// Why:
///     Comparing the length and digest catches a changed service program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileFingerprint = { length: number; hash: Uint8Array };
/// ```
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct FileFingerprint {
    /// The file's byte length.
    pub length: u64,
    /// The SHA-256 digest of the file's bytes.
    pub hash: [u8; SHA256_BYTES],
}

/// What:
///     `fingerprint_bytes` computes the fingerprint of one byte slice.
/// Why:
///     File and pure tests share one hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fingerprintBytes(bytes: Uint8Array): FileFingerprint {
///   return { length: bytes.length, hash: new Uint8Array(createHash('sha256').update(bytes).digest()) };
/// }
/// ```
pub fn fingerprint_bytes(bytes: &[u8]) -> FileFingerprint {
    // `Sha256::digest` returns the 32-byte SHA-256 digest of the whole slice.
    let digest = Sha256::digest(bytes);
    // `hash` copies the digest into the fixed array the record stores.
    let mut hash: [u8; SHA256_BYTES] = [0; SHA256_BYTES];
    hash.copy_from_slice(digest.as_slice());
    // `length` gives the byte count in the same value as the hash.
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
    // `std::fs::read` reads the complete program bytes or returns an error.
    let bytes: Vec<u8> = std::fs::read(path).map_err(|error| {
        return format!("cannot read {}: {error}", path.display());
    })?;
    // `fingerprint_bytes` computes the same digest the console sent.
    return Ok(fingerprint_bytes(bytes.as_slice()));
}

/// What:
///     `mod tests` declares the sidecar fingerprint controls.
/// Why:
///     Known SHA-256 vectors and changed bytes are pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `file_fingerprint_tests.rs` beside `file_fingerprint.rs`.
/// ```
#[cfg(test)]
#[path = "file_fingerprint_tests.rs"]
mod tests;
