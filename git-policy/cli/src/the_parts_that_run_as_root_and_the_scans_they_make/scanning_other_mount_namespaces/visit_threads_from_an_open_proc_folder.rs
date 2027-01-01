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
///  Visit numeric threads with a function and the caller's state.
/// Why:
///  Return the open directory so table reads can use that same procfs even if its name moves.
///  A process can disappear while we are listing it.
///  Keep visiting the remaining processes when that happens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// visitThreads(root, 'task', state, (state, proc, path, tid) => group(state, proc, path, tid));
/// ```
///
/// # Errors
/// The supplied procfs root could not be opened for listing.
pub(super) fn visit_threads_with<Context>(
    root: &Path,
    threads_folder: &str,
    context: &mut Context,
    visit: fn(&mut Context, BorrowedFd<'_>, &Path, u32),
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
            visit(context, proc, &task.join(name), tid);
        }
    }
    return Ok(listing);
}

/// What:
///  The state one control's function receives on each thread.
/// Why:
///  A control supplies a closure and keeps the listing's own open-directory behaviour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ClosureContext { constructor(readonly visit: (proc, relative, tid) => void) {} }
/// ```
#[cfg(test)]
struct ClosureContext<'a, Visit: FnMut(BorrowedFd<'_>, &Path, u32)> {
    /// The function the control hands in.
    visit: &'a mut Visit,
}

/// What:
///  Calls a control's function for one visited thread.
/// Why:
///  The listing hands each thread through this named function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (context, proc, relative, tid) => context.visit(proc, relative, tid)
/// ```
#[cfg(test)]
fn call_closure<Visit: FnMut(BorrowedFd<'_>, &Path, u32)>(
    context: &mut ClosureContext<'_, Visit>,
    proc: BorrowedFd<'_>,
    relative: &Path,
    tid: u32,
) {
    (context.visit)(proc, relative, tid);
}

/// What:
///  Visit numeric threads with a function that receives each one.
/// Why:
///  Controls keep their own function while the production callers pass a visitor type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// visitThreads(root, 'task', (proc, path, tid) => group(proc, path, tid));
/// ```
///
/// # Errors
/// The supplied procfs root could not be opened for listing.
#[cfg(test)]
pub(super) fn visit_threads<Visit: FnMut(BorrowedFd<'_>, &Path, u32)>(
    root: &Path,
    threads_folder: &str,
    mut visit: Visit,
) -> std::io::Result<Dir> {
    let mut context = ClosureContext {
        visit: &mut visit,
    };
    return visit_threads_with(root, threads_folder, &mut context, call_closure::<Visit>);
}
