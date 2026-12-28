//! What:
//!  The bytes and Git mode of one built file a merge takes into its tree.
//! Why:
//!  A built file is read as a plain file under a measured limit and recorded as a symbolic link,
//!  an executable plain file or an ordinary one,
//!  so the merge tree holds exactly what the build wrote.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const bytes = readBuiltFile(path); const mode = builtFileMode(path);
//! ```

/// The reader of a plain file that cannot wait on a named pipe.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
/// A borrowed filesystem path to the built file.
use std::path::Path;
/// The mode bits a built file's executable flag is read from.
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// The most bytes one built file may hold when its bytes are taken into the merge tree.
/// Measured on 2026-12-16:
/// the largest committed plugin bundle on this tree was `claude-spawn/bundle/node/cli.mjs` at 611,527 bytes,
/// so 64 MiB is over a hundred times the largest and holds any bundle the build could write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILT_FILE_LIMIT = 64 * 1024 * 1024;
/// ```
pub(crate) const BUILT_FILE_LIMIT: u64 = 64 * 1024 * 1024;

/// The bytes of one built file,
/// read as a plain file under `BUILT_FILE_LIMIT`.
pub(crate) fn read_built_file(path: &Path) -> Result<Vec<u8>, String> {
    return match read_plain_file(path, BUILT_FILE_LIMIT) {
        Ok(bytes) => Ok(bytes),
        Err(error) => Err(format!("{} could not be read: {error}", path.display())),
    };
}

/// The Git mode a signed-in built file is recorded with:
/// a symbolic link,
/// an executable plain file,
/// or an ordinary one.
pub(crate) fn built_file_mode(path: &Path) -> Result<u32, String> {
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(found) => found,
        Err(error) => return Err(format!("{} could not be stat-ed: {error}", path.display())),
    };
    if metadata.file_type().is_symlink() {
        return Ok(0o120000);
    }
    #[cfg(unix)]
    if metadata.permissions().mode() & 0o111 != 0 {
        return Ok(0o100755);
    }
    return Ok(0o100644);
}
