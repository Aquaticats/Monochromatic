//! What:
//!  The two child variables that select a private index and its object store.
//! Why:
//!   Both candidate reads and corrections must name the same pair.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! ({ GIT_INDEX_FILE: indexPath, GIT_OBJECT_DIRECTORY: objectDirectory })
//! ```

/// Operating-system text of raw bytes.
use std::ffi::OsString;
/// Filesystem paths.
use std::path::Path;

/// The variable that names the index a Git child reads.
const INDEX_FILE_VARIABLE: &str = "GIT_INDEX_FILE";
/// The variable that names the object store a Git child writes to.
const OBJECT_DIRECTORY_VARIABLE: &str = "GIT_OBJECT_DIRECTORY";

/// What:
///  The two child variables that select a private index and its object store.
/// Why:
///   Both candidate reads and corrections must name the same pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ GIT_INDEX_FILE: indexPath, GIT_OBJECT_DIRECTORY: objectDirectory })
/// ```
pub(super) fn private_entries(
    index: &Path,
    object_directory: &Path,
) -> Vec<(OsString, OsString)> {
    return vec![
        (
            OsString::from(INDEX_FILE_VARIABLE),
            index.as_os_str().to_os_string(),
        ),
        (
            OsString::from(OBJECT_DIRECTORY_VARIABLE),
            object_directory.as_os_str().to_os_string(),
        ),
    ];
}
