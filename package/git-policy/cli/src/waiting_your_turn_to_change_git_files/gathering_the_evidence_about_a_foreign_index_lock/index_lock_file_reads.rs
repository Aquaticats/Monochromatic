//! What:
//!  Reads an `index.lock`'s identity,
//!  its content judgement and whether a path is missing.
//! Why:
//!  The lock evidence and its waiting notice share one reading of the lock file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! readLockMetadata(path); isMissing(error); judgeLockContent(lock, index);
//! ```

use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::whole_index_judged_from_the_file::{
    IndexContent,
    judge_index_at,
};
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::open_plain_file;
use std::path::Path;

/// What:
///  A lock's identity and change time,
///  read without following links.
/// Why:
///   `LockFileMetadata`;
///  the change time is whole milliseconds,
///  as `Number(stat.ctimeMs)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LockFileMetadata = { device: bigint; inode: bigint; ctimeMs: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LockMetadata {
    /// Device number.
    pub device: u64,
    /// Inode number.
    pub inode: u64,
    /// Status change time in whole milliseconds since the epoch.
    pub ctime_ms: i64,
}

/// What:
///  A lock's metadata without following links,
///  or nothing when it does not exist.
/// Why:
///   `readLockMetadata`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readLockMetadata(lockPath: string): Promise<LockFileMetadata | typeof LOCK_ABSENT>;
/// ```
pub fn read_lock_metadata(lock_path: &Path) -> std::io::Result<Option<LockMetadata>> {
    let metadata: std::fs::Metadata = match std::fs::symlink_metadata(lock_path) {
        Ok(found) => found,
        Err(error) if is_missing(&error) => return Ok(None),
        Err(error) => return Err(error),
    };
    #[cfg(unix)]
    {
        /// The Unix metadata accessors,
        ///  for the device,
        ///  inode and change time.
        use std::os::unix::fs::MetadataExt;
        return Ok(Some(LockMetadata {
            device: metadata.dev(),
            inode: metadata.ino(),
            ctime_ms: metadata.ctime() * 1000 + metadata.ctime_nsec() / 1_000_000,
        }));
    }
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(unix))]
    {
        let changed: i64 = match metadata.modified() {
            Ok(time) => match time.duration_since(std::time::UNIX_EPOCH) {
                Ok(elapsed) => i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX),
                Err(_) => 0,
            },
            Err(_) => 0,
        };
        return Ok(Some(LockMetadata {
            device: 0,
            inode: 0,
            ctime_ms: changed,
        }));
    }
}

/// What:
///  Whether an error means the path does not exist.
/// Why:
///   `isMissing`:
///  `ENOENT` and `ENOTDIR`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.code === 'ENOENT' || error.code === 'ENOTDIR'
/// ```
pub(crate) fn is_missing(error: &std::io::Error) -> bool {
    return matches!(
        error.kind(),
        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
    );
}

/// Judges the lock file at `lock_path`,
/// or says why it could not be opened.
pub(crate) fn judge_lock_content(
    lock_path: &Path,
    real_index: &Path,
) -> Option<IndexContent> {
    let mut file: std::fs::File = match open_plain_file(lock_path) {
        Ok(opened) => opened,
        Err(error) if is_missing(&error) => return None,
        Err(error) => {
            return Some(IndexContent::Unjudged(format!(
                "the lock could not be opened: {error}"
            )));
        }
    };
    return Some(judge_index_at(&mut file, real_index));
}
