//! What:
//!  What the settle of an untouched clone and the comparison of the trees both use:
//!  writing a clone's pending pages out,
//!  and the name under which the add's timing record says why the trees were compared.
//! Why:
//!  Each of the two calls the other's neighbours,
//!  so what they share stands apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! syncTheFolder(cloneRoot);
//! note(COMPARE_REASON_NOTE, reason);
//! ```

/// Import the borrowed path.
/// What:
///  `Path` is a borrowed view of a path,
///  where `PathBuf` owns it.
/// Why:
///  The folder is only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string path.
/// ```
use std::path::Path;

/// The add timing record's note saying why a copy had to be compared.
pub(crate) const COMPARE_REASON_NOTE: &str = "zfsCompareReason";

/// Sync the file system that holds one open folder.
pub(crate) fn sync_the_folder(folder: &Path) -> Result<(), String> {
    let held: std::fs::File = match crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root(folder) {
        Ok(file) => file,
        Err(error) => {
            return Err(format!(
                "the clone folder {} cannot be opened for its sync ({error})",
                folder.display()
            ));
        }
    };
    use std::os::fd::AsRawFd as _;
    // SAFETY: the descriptor is open for the folder on the mount being synced.
    let answer: libc::c_int = unsafe { libc::syncfs(held.as_raw_fd()) };
    if answer != 0 {
        return Err(format!(
            "the clone folder {} could not be synced ({})",
            folder.display(),
            std::io::Error::last_os_error()
        ));
    }
    return Ok(());
}
