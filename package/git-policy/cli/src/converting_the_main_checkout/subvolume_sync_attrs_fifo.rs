//! What:
//!  The named pipes (FIFOs) of a copied tree:
//!  one opened without blocking so the attribute calls can use its descriptor.
//! Why:
//!  A pipe is part of the tree and has an owner,
//!  times and attributes like any other entry,
//!  and opening it read-only with `O_NONBLOCK` succeeds whether or not a writer exists,
//!  while `O_NOFOLLOW` refuses a link put in its place.
//!  Sockets and device nodes are not recreated (the report lists them).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const handle = await open(path, constants.O_RDONLY | constants.O_NONBLOCK | constants.O_NOFOLLOW);
//! ```

use std::fs::File;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

/// What:
///  Open a named pipe without blocking,
/// so attribute calls can use its descriptor.
/// Why:
///   Opening a pipe read-only with `O_NONBLOCK` succeeds at once whether or not a writer exists,
/// and `O_NOFOLLOW` refuses a link put in its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handle = await open(path, constants.O_RDONLY | constants.O_NONBLOCK | constants.O_NOFOLLOW);
/// ```
pub fn open_fifo(path: &Path) -> std::io::Result<File> {
    return std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(path);
}
