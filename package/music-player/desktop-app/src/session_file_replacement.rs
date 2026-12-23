//! Replacing the session file atomically.
//!
//! What:
//!  The one place a session file is replaced:
//!  the process-wide save lock,
//!  and `replace_file`,
//!  which writes a temporary file beside the target and renames it over.
//! Why:
//!  A save must publish either the whole new session or the previous one,
//!  never a half-written file,
//!  and this machinery has nothing to do with the record's shape or its migration,
//!  so it gets a file of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // One lock for the whole process: overlapping saves would share one temporary file name.
//! const saveLock = new Mutex();
//! function replaceFile(path: string, bytes: Uint8Array): void {
//!   const temporary = `${path}.tmp`;
//!   writeFileSync(temporary, bytes); // no fsync
//!   renameSync(temporary, path); // atomic inside one directory
//! }
//! ```

/// Borrowed filesystem path of the file being replaced.
use std::path::Path;

/// What:
/// `SAVE_LOCK` serializes the replacements of session files inside this process.
/// Why:
/// the controller and the settings and template editors save from different threads,
/// and the replacement uses one temporary file name per target,
/// so two overlapping saves would write into the same temporary file.
static SAVE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// What:
/// `replace_file` writes `bytes` to a temporary file beside `path`
/// and renames it over `path`.
/// Why:
/// `std::fs::write` truncates the target before the new bytes land,
/// so a crash or kill during the write left a half-written session that failed to parse on the next launch.
/// A rename inside one directory is atomic on one filesystem,
/// so `path` is always either the previous complete file or the new complete file.
/// The temporary file shares the directory because a rename across filesystems is not atomic.
/// Nothing is forced to the disk:
/// the controller saves on the thread that keeps the sound going,
/// and a busy hard disk can take longer for that than the sound lasts that is ready to play.
/// After a power loss some filesystems can therefore show an empty file,
/// which is read as no session.
/// The owner on 2026-12-23:
/// "That fsync is unnecessary."
/// A failed save removes its temporary file and leaves `path` as it was;
/// a temporary file left by a killed save is truncated by the next one.
pub(crate) fn replace_file(
    path: &Path,
    bytes: &[u8],
) -> std::io::Result<()> {
    let Some(name) = path.file_name() else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("the configuration path {} has no file name", path.display()),
        ));
    };
    let mut temporary_name = name.to_os_string();
    temporary_name.push(".tmp");
    let temporary = path.with_file_name(temporary_name);
    let _guard = SAVE_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let written = match std::fs::write(&temporary, bytes) {
        Ok(()) => std::fs::rename(&temporary, path),
        Err(error) => Err(error),
    };
    if written.is_err()
        && let Err(error) = std::fs::remove_file(&temporary)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!(?error, path = %temporary.display(), "failed to remove the temporary configuration file");
    }
    return written;
}
