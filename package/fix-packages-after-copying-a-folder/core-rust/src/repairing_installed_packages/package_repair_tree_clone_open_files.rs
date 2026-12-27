//! What:
//!  The share of the process's open-file limit that every tree clone of this process holds together,
//!  and the words that tell an out-of-open-files error from another.
//! Why:
//!   A clone opens a file in the source and one in the destination at once,
//! and several fillings of one commit service run at once,
//! while the same process also holds sockets,
//! background sync records and the descriptors of the work a person waits for.
//! A clone that took descriptors without a bound of its own could leave the whole process with none,
//! and an open that fails with `EMFILE` costs the filling the worktree's build directory.
//! So every open a clone makes takes room from one budget of the whole process,
//! which waits for room and never fails,
//! and is half the soft limit of open files the process has at that moment.
//! A clone that cannot open two files at once because the process is at its limit
//! copies one file at a time instead,
//!  reading the source whole and closing it before the destination is opened.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const room = await holdOpenFileRoom(2);
//! try { ... } finally { room.release(); }
//! ```

use std::sync::{
    Condvar,
    Mutex,
    PoisonError,
};

/// The share the process's soft limit of open files divides among the budget's callers.
/// Why:
///  The rest covers the sockets,
/// records and pipes of the same process.
///  Two is the smallest share that lets one clone open its source and its destination at once.
const SHARE_OF_THE_SOFT_LIMIT: u64 = 2;

/// The most descriptors the whole budget grants at once.
/// Why:
///  A process whose hard limit was raised at the service's start has a limit far above what clones need,
///  and the bound states what this work may hold together apart from that limit.
pub const MOST_OPEN_FILES_HELD_BY_CLONES: usize = 256;

/// The descriptors every clone of this process holds together now.
static HELD: Mutex<usize> = Mutex::new(0);

/// Wakes the callers waiting for room when a clone releases descriptors.
static RELEASED: Condvar = Condvar::new();

/// What:
///  The soft limit of open files this process has now,
///  in descriptors,
///  or nothing when the system gives no number for it.
/// Why:
///   A control lowers the limit in a child of its own before it clones,
/// so the limit is read at the hold rather than once per process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function softOpenFileLimit(): number | undefined { const r = getrlimit(RLIMIT_NOFILE); return r ? r.rlim_cur : undefined; }
/// ```
fn soft_open_file_limit() -> Option<u64> {
    let mut held: libc::rlimit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `getrlimit` writes the one `rlimit` this function owns.
    let read: libc::c_int = unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut held) };
    if read != 0 {
        return None;
    }
    return Some(held.rlim_cur);
}

/// What:
///  How many descriptors all clones of a process may hold together under a soft limit `soft`.
/// Why:
///   A share of the process's own limit leaves the rest to the sockets,
///  records and pipes of the same process,
///  and the cap bounds what clones hold together when the soft limit is a large hard one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const boundFromSoft = (soft) => Math.min(Math.max(Math.floor(soft / SHARE_OF_THE_SOFT_LIMIT), 2), MOST_OPEN_FILES_HELD_BY_CLONES);
/// ```
pub fn bound_from_soft_open_file_limit(soft: u64) -> usize {
    let share: u64 = soft / SHARE_OF_THE_SOFT_LIMIT;
    return usize::try_from(share)
        .unwrap_or(MOST_OPEN_FILES_HELD_BY_CLONES)
        .clamp(2, MOST_OPEN_FILES_HELD_BY_CLONES);
}

/// What:
///  The room one clone holds for as long as it holds descriptors open.
/// Why:
///   A guard releases its share however the code that took it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OpenFileRoom { release() { ... } }
/// ```
pub struct OpenFileRoom {
    /// How many descriptors this guard counts against the budget.
    held: usize,
}

impl Drop for OpenFileRoom {
    /// Gives this guard's descriptors back and wakes every waiter.
    fn drop(&mut self) {
        let mut used: std::sync::MutexGuard<'_, usize> =
            HELD.lock().unwrap_or_else(PoisonError::into_inner);
        *used = used.saturating_sub(self.held);
        RELEASED.notify_all();
    }
}

/// What:
///  Wait until the whole budget of this process has room for `needed` descriptors,
///  and return the room held.
/// Why:
///   The budget waits and never fails:
///  a clone that needs room waits for another clone to close its files,
///  and a bound too small for `needed` grants only what the bound allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function holdOpenFileRoom(needed) { wait until held + want <= bound; held += want; return room; }
/// ```
pub fn hold_open_file_room(needed: usize) -> OpenFileRoom {
    let bound: usize = match soft_open_file_limit() {
        Some(soft) => bound_from_soft_open_file_limit(soft),
        None => MOST_OPEN_FILES_HELD_BY_CLONES,
    };
    let want: usize = needed.clamp(1, bound);
    let mut used: std::sync::MutexGuard<'_, usize> =
        HELD.lock().unwrap_or_else(PoisonError::into_inner);
    while used.saturating_add(want) > bound {
        used = RELEASED.wait(used).unwrap_or_else(PoisonError::into_inner);
    }
    *used = used.saturating_add(want);
    return OpenFileRoom {
        held: want,
    };
}

/// What:
///  Whether an operating system's error is the process or the system running out of open files.
/// Why:
///   The clone can hold one file at a time instead of two when the failure is `EMFILE` or `ENFILE`,
/// and a filling can wait and try again when it is told in words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isOutOfOpenFiles = (error) => error.rawOsError === EMFILE || error.rawOsError === ENFILE;
/// ```
pub fn is_out_of_open_files(error: &std::io::Error) -> bool {
    return matches!(error.raw_os_error(), Some(libc::EMFILE | libc::ENFILE));
}

/// What:
///  Whether the words a step failed with name the process or the system running out of open files.
/// Why:
///   The filling and the service read only the text a failed step returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const saidOutOfOpenFiles = (said) => said.includes('Too many open files');
/// ```
pub fn said_out_of_open_files(said: &str) -> bool {
    return said.contains("Too many open files");
}

#[cfg(test)]
#[path = "package_repair_tree_clone_open_files_tests.rs"]
mod tests;
