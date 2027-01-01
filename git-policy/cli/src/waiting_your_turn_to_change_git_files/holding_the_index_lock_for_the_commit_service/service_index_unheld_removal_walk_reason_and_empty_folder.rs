//! What:
//!  The holder scan source of an unheld lock removal,
//!  the prefix of a scan reason for a process it could not read,
//!  and the removal of an empty set-aside folder.
//! Why:
//!  The removal takes its scan from the caller or the platform,
//!  counts a refused descriptor under a reason of its own,
//!  and leaves no empty folder when nothing was set aside.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const UNREADABLE_PROCESS_REASON = "PID ";
//! type Walk = { kind: "given"; scan: Scan } | { kind: "recording"; holders: Slot };
//! ```

use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::HoldersWalk;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_scan_evidence::HolderEvidence;
use std::path::Path;

/// What every reason of a scan begins with when one process's descriptors were refused,
/// as opposed to a scan cut at its bound or unable to list the processes,
/// which say something else.
/// Why:
///  A process this account may not look into says nothing about whether a lock is used,
///  while a scan that did not finish has not proved the lock unheld.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNREADABLE_PROCESS_REASON = 'PID ';
/// ```
pub(crate) const UNREADABLE_PROCESS_REASON: &str = "PID ";
/// What:
///  Where the holder scan of a removal comes from.
/// Why:
///  Tests hand a scan of their own,
///  and the waiter records the scan it makes for its later look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Walk = { kind: 'given'; scan: (path, device, inode) => HolderEvidence }
///   | { kind: 'recording'; holders: { current: HoldersWalk | undefined } };
/// ```
pub(crate) enum Walk<'a> {
    /// A scan the caller states.
    Given(&'a dyn Fn(&Path, u64, u64) -> HolderEvidence),
    /// The platform's own scan,
    /// recorded in the waiter's slot.
    Recording(&'a std::cell::RefCell<Option<HoldersWalk>>),
}

/// What:
///  Removes the set-aside folder when nothing was moved into it.
/// Why:
///  A removal that failed before a file was set aside must leave no empty folder in the discarded store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeEmptyFolder(folder) // rmdir(folder), ignore failure
/// ```
pub(crate) fn remove_empty_set_aside_folder(folder: &Path) {
    let _removed = std::fs::remove_dir(folder);
}
