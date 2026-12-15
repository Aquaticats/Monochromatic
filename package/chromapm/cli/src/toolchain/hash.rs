//! What:
//! SHA-256 as lowercase hex,
//! for bytes in memory and for files.
//! Why:
//! The lock's digest,
//! a downloaded archive's check against the lock,
//! and the plan and lock revisions all
//!           use the same hash,
//! so one place holds the formatting.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { createHash } from 'node:crypto';
//! export const sha256Hex = (bytes: Uint8Array) => createHash('sha256').update(bytes).digest('hex');
//! ```

/// What:
/// Imports the `Digest` trait (the `new`,
/// `update`,
/// `finalize` methods) and the SHA-256 type from `sha2`.
/// Why:
/// The trait must be in scope for the methods to be callable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::{
    Digest,
    Sha256,
};

/// Imports `File` from `std::fs`.
use std::fs::File;
/// Imports `Read` from `std::io`.
use std::io::Read;
/// Imports `Path` from `std::path`.
use std::path::Path;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The size of the buffer a file is hashed through,
/// in bytes.
const READ_CHUNK_BYTES: usize = 64 * 1024;

/// What:
/// Turns a digest (raw bytes) into lowercase hex text,
/// two characters per byte.
/// Why:
/// The lock stores hex,
/// as `sha256sum` prints it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(bytes).toString('hex')
/// ```
pub fn hex_of_digest(bytes: &[u8]) -> String {
    /// Write both digits directly into the final string for each byte.
    use std::fmt::Write as _;
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(&mut text, "{byte:02x}").expect("format a digest into a string");
    }
    return text;
}

/// SHA-256 of `bytes` as 64 lowercase hex characters.
pub fn sha256_hex(bytes: &[u8]) -> String {
    return hex_of_digest(Sha256::digest(bytes).as_slice());
}

/// What:
/// SHA-256 of the file at `path`,
/// read in chunks so a large archive never sits in memory whole.
/// Why:
/// Archives are tens of megabytes;
/// the check runs before anything is extracted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function sha256File(path: string): Promise<string>
/// ```
pub fn sha256_file(path: &Path) -> Result<String, String> {
    let file: File = match File::open(path) {
        Ok(opened) => opened,
        Err(error) => {
            return Err(format!(
                "cannot open {} to hash it: {error}",
                shown_in_a_sentence(path)
            ));
        }
    };
    return hash_stream(file, path);
}

/// What:
/// The digest of an ordinary cached download within the network download limit.
/// Why:
/// A matching name and byte count do not prove that the archive matches this lock.
/// Another installer can replace or extend the file during a read.
/// Read at most one byte past the limit and decline a file whose length changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cachedDigest(path: string, limit: number): string | undefined
/// ```
pub(super) fn cached_digest(
    path: &Path,
    limit: u64,
) -> Option<String> {
    let saved = path.symlink_metadata().ok()?;
    if !saved.is_file() || saved.len() > limit {
        return None;
    }
    // Open without following a late symlink or waiting for a pipe writer.
    #[cfg(unix)]
    let file = {
        /// A nonblocking open of the original file without following a link.
        use rustix::fs::{
            Mode,
            OFlags,
            open,
        };
        let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK;
        File::from(open(path, flags, Mode::empty()).ok()?)
    };
    #[cfg(not(unix))]
    let file = File::open(path).ok()?;
    let opened = file.metadata().ok()?;
    if !opened.is_file() || opened.len() != saved.len() {
        return None;
    }
    // A stream that ended at the observed length has exactly one byte left in its allowance.
    let mut stream = file.take(opened.len().checked_add(1)?);
    let digest = hash_stream(&mut stream, path).ok()?;
    if stream.limit() != 1 {
        return None;
    }
    return Some(digest);
}

/// Both the archive verifier and the cache reader hash the input a fixed-size chunk at a time.
/// The caller chooses the maximum length when it opens a cached file.
fn hash_stream(
    mut file: impl Read,
    path: &Path,
) -> Result<String, String> {
    let mut hasher: Sha256 = Sha256::new();
    let mut buffer: Vec<u8> = vec![0; READ_CHUNK_BYTES];
    loop {
        let read: usize = match file.read(&mut buffer) {
            Ok(count) => count,
            Err(error) => {
                return Err(format!(
                    "cannot read {} to hash it: {error}",
                    shown_in_a_sentence(path)
                ));
            }
        };
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    return Ok(hex_of_digest(hasher.finalize().as_slice()));
}
