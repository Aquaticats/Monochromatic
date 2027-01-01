//! What:
//!  The low-level facts a guarded content read uses:
//!  a file's state from its metadata,
//!  the streaming SHA-256 of an open file,
//!  and the refusal for a file that changed while it was examined.
//! Why:
//!  The content decision and the attribute reader both compare file states,
//!  and keeping these independent of the judge lets the reading part use them without a file loop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const same = sameState(before, after);
//! const digest = sha256OfOpenFile(file, size);
//! ```

use sha2::Digest as _;
use std::io::Read;
use std::os::unix::fs::MetadataExt;

/// What:
///  The SHA-256 digest of `size` bytes of the open file,
/// or nothing when the file ends at another length.
/// Why:
///  A large file is hashed in pieces and never held whole in memory,
/// and a file that grows under the read cannot make the read run past `size`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sha256OfOpenFile(file: File, size: number): Buffer | undefined;
/// ```
pub(super) fn sha256_of_open_file(
    file: &std::fs::File,
    size: u64,
) -> std::io::Result<Option<[u8; 32]>> {
    // What: `Sha256::new()` is an empty streaming hasher.
    // Why:  the file's bytes are hashed in pieces instead of all at once.
    let mut hasher: sha2::Sha256 = sha2::Sha256::new();
    // What: `.take(size + 1)` bounds the reader to one byte past the expected size.
    // Why:  a file that grew cannot make the read unbounded.
    let mut bounded: std::io::Take<&std::fs::File> = file.take(size.saturating_add(1));
    // What: `[0; 64 * 1024]` is a fixed buffer of 64 KiB.
    // Why:  the pieces are small enough to stay off the heap.
    let mut buffer: [u8; 64 * 1024] = [0; 64 * 1024];
    let mut total: u64 = 0;
    loop {
        let read: usize = match bounded.read(&mut buffer) {
            Ok(read) => read,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if read == 0 {
            break;
        }
        // What: `.saturating_add` adds without wrapping.
        // Why:  a huge length cannot turn the count negative.
        total = total.saturating_add(read as u64);
        if total > size {
            // What: `Ok(None)` says the file did not hold exactly `size` bytes.
            // Why:  the caller treats that as no digest.
            return Ok(None);
        }
        hasher.update(&buffer[..read]);
    }
    if total != size {
        return Ok(None);
    }
    // What: `.finalize().into()` finishes the hash and converts it to 32 bytes.
    // Why:  the caller compares those bytes' hexadecimal spelling.
    return Ok(Some(hasher.finalize().into()));
}

/// Whether two metadata describe one unchanged file:
/// same object,
/// size,
/// mode and times.
pub(crate) fn same_state(
    first: &std::fs::Metadata,
    second: &std::fs::Metadata,
) -> bool {
    return first.dev() == second.dev()
        && first.ino() == second.ino()
        && first.size() == second.size()
        && first.mode() == second.mode()
        && first.mtime() == second.mtime()
        && first.mtime_nsec() == second.mtime_nsec()
        && first.ctime() == second.ctime()
        && first.ctime_nsec() == second.ctime_nsec();
}

/// What:
///  The refusal for a file that changed while it was examined.
/// Why:
///   A file that moves under the check cannot be proven equal to the committed content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${shown} changed while it was examined, so it cannot be proven equal to the committed content`
/// ```
pub(super) fn changed_while_examined(shown: &str) -> String {
    return format!(
        "{shown} changed while it was examined, so it cannot be proven equal to the committed content"
    );
}
