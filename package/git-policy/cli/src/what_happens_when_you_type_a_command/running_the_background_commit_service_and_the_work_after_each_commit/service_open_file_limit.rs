//! What:
//!  Raising the commit service's soft open-file limit to its hard one at its start,
//!  and giving every child program it starts the old soft limit back.
//! Why:
//!   A service holds sockets,
//!  background sync records and the files of several fillings and commits at once,
//!  and its soft limit of 1024 descriptors was met while a filling cloned a build directory.
//!  The hard limit is the system's own bound on this process and raising the soft limit to it
//!  costs the service nothing,
//!  while a child program must keep the old soft limit,
//!  because some programs loop over every possible descriptor and would loop over a million.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const old = getrlimit(RLIMIT_NOFILE); if (old.cur < old.max && old.max !== Infinity) setrlimit(RLIMIT_NOFILE, { cur: old.max, max: old.max }); keepForChildren(old.cur, old.max);
//! ```

use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::keep_the_old_open_file_limit_for_child_programs;

/// What:
///  Raise this process's soft limit of open files to its hard one when the hard one is a number,
///  and remember the old pair for every child this process starts.
/// Why:
///   The hard limit bounds what the system grants this account's processes;
///  a hard limit of infinity speaks against the raise,
///  since a program given it would loop over every possible descriptor.
///  Every failure leaves the limits as they were,
///  because a service that cannot raise its limit still serves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeTheHardOpenFileLimit() { const had = getrlimit(RLIMIT_NOFILE); if (had.cur >= had.max || had.max === Infinity) return; setrlimit(RLIMIT_NOFILE, { cur: had.max, max: had.max }); keepForChildren(had.cur, had.max); }
/// ```
pub(crate) fn take_the_hard_open_file_limit() {
    let mut had: libc::rlimit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `getrlimit` writes the one `rlimit` this function owns.
    let read: libc::c_int = unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut had) };
    if read != 0 {
        return;
    }
    if had.rlim_cur >= had.rlim_max || had.rlim_max == libc::RLIM_INFINITY {
        return;
    }
    let raised: libc::rlimit = libc::rlimit {
        rlim_cur: had.rlim_max,
        rlim_max: had.rlim_max,
    };
    // SAFETY: `setrlimit` reads the one `rlimit` this function owns.
    let written: libc::c_int = unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &raw const raised) };
    if written != 0 {
        return;
    }
    keep_the_old_open_file_limit_for_child_programs(had.rlim_cur, had.rlim_max);
}

/// What:
///  The pair of open-file limits a process has now:
///  the soft one and the hard one.
/// Why:
///   A control reads both to show that the raise leaves the soft limit at the hard one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openFileLimits(): [number, number] { const had = getrlimit(RLIMIT_NOFILE); return [had.cur, had.max]; }
/// ```
#[cfg(test)]
pub(crate) fn open_file_limits() -> (u64, u64) {
    let mut had: libc::rlimit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `getrlimit` writes the one `rlimit` this function owns.
    let read: libc::c_int = unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut had) };
    assert_eq!(read, 0, "the open-file limits of this process can be read");
    return (had.rlim_cur, had.rlim_max);
}
