//! What:
//!  The operating-system answers a control-group reader treats as an absent file,
//!  a file being removed,
//!  or a rejected path shape.
//! Why:
//!  A control group gives its files up one at a time while its directory goes,
//!  and a removed file answers `ENODEV` rather than `ENOENT`;
//!  both mean the file answered no figure.
//!  A directory where a file belongs or a file where a directory belongs is a host
//!  this reader cannot account for and must report instead of reading as absent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const isMissing = (error) => error?.code === 'ENOENT';
//! const isRemoved = (error) => error?.code === 'ENODEV';
//! ```

/// Import the input/output error type that carries the raw operating-system code.
use std::io;

/// Linux `ENOENT`:
/// no such file or directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENOENT = 2;
/// ```
const ENOENT_ERRNO: i32 = 2;
/// Linux `ENODEV`:
/// no such device,
/// the answer of a control-group file being removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENODEV = 19;
/// ```
const ENODEV_ERRNO: i32 = 19;
/// Linux `ENOTDIR`:
/// a path component names a regular file where a directory is required.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENOTDIR = 20;
/// ```
const ENOTDIR_ERRNO: i32 = 20;
/// Linux `EISDIR`:
/// a directory was read as a regular file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EISDIR = 21;
/// ```
const EISDIR_ERRNO: i32 = 21;

/// Whether an error is the operating system's answer for a path that is not there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isMissing(error: unknown): boolean
/// ```
pub fn is_missing(error: &io::Error) -> bool {
    return error.raw_os_error() == Some(ENOENT_ERRNO);
}

/// Whether an error is the kernel's answer for a control-group file it is removing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isRemoved(error: unknown): boolean
/// ```
pub fn is_removed(error: &io::Error) -> bool {
    return error.raw_os_error() == Some(ENODEV_ERRNO);
}

/// Whether an error is the operating system's answer for a path component that is not a directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isNotADirectory(error: unknown): boolean
/// ```
pub fn is_not_a_directory(error: &io::Error) -> bool {
    return error.raw_os_error() == Some(ENOTDIR_ERRNO);
}

/// Whether an error is the operating system's answer for reading a directory as a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isADirectory(error: unknown): boolean
/// ```
pub fn is_a_directory(error: &io::Error) -> bool {
    return error.raw_os_error() == Some(EISDIR_ERRNO);
}

/// Name the captured error code of an operating-system error,
/// when it is one this group names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function errorCodeName(error: NodeJS.ErrnoException): string | null
/// ```
pub fn error_code_name(error: &io::Error) -> Option<&'static str> {
    return match error.raw_os_error() {
        Some(ENOENT_ERRNO) => Some("ENOENT"),
        Some(ENODEV_ERRNO) => Some("ENODEV"),
        Some(ENOTDIR_ERRNO) => Some("ENOTDIR"),
        Some(EISDIR_ERRNO) => Some("EISDIR"),
        _ => None,
    };
}
