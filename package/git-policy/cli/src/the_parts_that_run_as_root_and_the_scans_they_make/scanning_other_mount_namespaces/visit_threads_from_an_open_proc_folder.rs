//! What:
//!  The kernel's thread folders under one open procfs directory.
//! Why:
//!  Resolving an absolute path for every thread crosses the root filesystem at every lookup.
//!  In a guest with a shared root this exhausted the boot probe's deadline.
//!  Keep the directory open for this pass alone,
//!  without changing the working directory or reusing a previous pass's thread list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! visitThreads('/proc', 'task', (proc, path, tid) => readLinksAt(proc, path, tid));
//! ```

use rustix::fs::{
    Dir,
    Mode,
    OFlags,
    open,
    openat,
};
use std::os::fd::BorrowedFd;
use std::path::Path;

/// What:
///  Visit numeric threads with their path relative to the open folder.
/// Why:
///  Return the open directory so table reads can use that same procfs even if its name moves.
///  A process can disappear while we are listing it.
///  Keep visiting the remaining processes when that happens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// visitThreads(root, 'task', (proc, path, tid) => group(proc, path, tid));
/// ```
///
/// # Errors
/// The supplied procfs root could not be opened for listing.
pub(super) fn visit_threads(
    root: &Path,
    threads_folder: &str,
    mut visit: impl FnMut(BorrowedFd<'_>, &Path, u32),
) -> std::io::Result<Dir> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
    let mut listing = Dir::new(open(root, flags, Mode::empty())?)?;
    while let Some(read_entry) = listing.next() {
        let Ok(entry) = read_entry else {
            continue;
        };
        let proc = listing.fd()?;
        let Ok(pid) = entry.file_name().to_str() else {
            continue;
        };
        if pid.parse::<u32>().is_err() {
            continue;
        }
        let task = Path::new(pid).join(threads_folder);
        let Ok(mut threads) = openat(proc, &task, flags, Mode::empty()).and_then(Dir::new) else {
            continue;
        };
        // An entry that disappeared while this task exited ends just this task's listing.
        while let Some(Ok(listed)) = threads.next() {
            let Ok(name) = listed.file_name().to_str() else {
                continue;
            };
            let Ok(tid) = name.parse::<u32>() else {
                continue;
            };
            visit(proc, &task.join(name), tid);
        }
    }
    return Ok(listing);
}
