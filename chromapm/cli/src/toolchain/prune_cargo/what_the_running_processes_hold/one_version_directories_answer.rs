//! What:
//! The answer one read of this account's processes gives
//! and the one question a version directory asks of it.
//! Why:
//! A version a running process uses stays only on readable evidence that the process uses it:
//! a program it runs,
//! a folder it stands in,
//! a file it holds open,
//! a mapping it made,
//! a file lock it holds,
//! or a command line that names a path in the copy.
//! A process that hides what it runs is evidence of nothing and keeps nothing,
//! whoever the process is,
//! and no program list,
//! program name or class of program decides anything.
//! Safety for a program whose file is removed comes from the removal:
//! the store renames a copy aside before unlinking it,
//! and the kernel keeps an open or mapped file alive until its last user closes or unmaps it.
//! A caller imports from `what_the_running_processes_hold` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // one-version-directories-answer.ts
//! export type WhatTheRunningProcessesHold = {
//!   pathsAProcessHolds: string[];
//!   heldLocks: HeldLock[];
//! };
//! // theAnswer.keeps(join(root, 'cargo', 'fd-find', '10.2.0')) // boolean
//! ```

/// Imports the held locks the kernel reported,
/// and the question whether one is held on a file inside a copy.
/// Why:
/// A lock held on a file in a copy is readable evidence that a process uses that copy,
/// and the lock table names devices and inodes rather than paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aLockedFileLiesIn, type HeldLock } from './the-held-locks.ts';
/// ```
use super::the_held_locks::{
    HeldLock,
    a_locked_file_lies_in,
};
/// Imports the borrowed version directory a question names,
/// and the owned paths the answer carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// What the one read of this account's processes found,
/// in the shape one version directory's question is answered from.
/// Why:
/// The pass reads the table and the lock table once and asks about each candidate afterwards,
/// so the readable evidence travels together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheRunningProcessesHold = {
///   pathsAProcessHolds: string[];
///   heldLocks: HeldLock[];
/// };
/// ```
#[derive(Clone, Debug)]
pub(in crate::toolchain) struct WhatTheRunningProcessesHold {
    /// The paths of this account's processes that were read as lying under the toolchain root,
    /// each of them something a process runs from,
    /// stands in,
    /// has open or mapped,
    /// or named on its command line.
    pub(in crate::toolchain::prune_cargo) paths_a_process_holds: Vec<PathBuf>,
    /// The file locks the kernel reports as held,
    /// which keep a copy when one of them is held on a file inside it.
    pub(in crate::toolchain::prune_cargo) held_locks: Vec<HeldLock>,
    /// Whether a global read failed,
    /// so every version stays rather than delete on no evidence at all.
    pub(in crate::toolchain::prune_cargo) keeps_every_copy: bool,
}

/// The methods of `WhatTheRunningProcessesHold`.
impl WhatTheRunningProcessesHold {
    /// What:
    /// Whether this pass keeps the path at `version_directory`,
    /// because a running process holds readable evidence that it uses the path.
    /// Why:
    /// A version a running process uses stays,
    /// and a downloaded archive a running process holds open or names is used the same way,
    /// while a process that hides what it runs leaves no readable evidence and keeps nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// keeps(versionDirectory: string): boolean { return this.keepsWithoutCounting(versionDirectory); }
    /// ```
    pub(in crate::toolchain) fn keeps(
        &self,
        version_directory: &Path,
    ) -> bool {
        return self.keeps_without_counting(version_directory);
    }

    /// What:
    /// Whether this pass keeps `version_directory`,
    /// adding its size to `held_back_room` when it does.
    /// Why:
    /// Every deletion site asks the same question and records the room a kept copy takes when the answer is yes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// keepsAndCounts(versionDirectory: string, heldBackRoom: { value: number }): boolean {
    ///   if (!this.keeps(versionDirectory)) return false;
    ///   heldBackRoom.value += sizeOf(versionDirectory);
    ///   return true;
    /// }
    /// ```
    pub(in crate::toolchain) fn keeps_and_counts(
        &self,
        version_directory: &Path,
        held_back_room: &mut u64,
    ) -> bool {
        if !self.keeps_without_counting(version_directory) {
            return false;
        }
        *held_back_room = held_back_room.saturating_add(crate::prune::size_of(version_directory));
        return true;
    }

    /// What:
    /// The keep question alone,
    /// without counting a kept copy's room.
    /// Why:
    /// One helper holds the evidence comparison so the counting answer and the plain answer cannot disagree.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private keepsWithoutCounting(versionDirectory: string): boolean
    /// ```
    fn keeps_without_counting(
        &self,
        version_directory: &Path,
    ) -> bool {
        if self.keeps_every_copy {
            return true;
        }
        for held in &self.paths_a_process_holds {
            // What: whether one path a process named lies inside the version directory.
            // Why: a file, a folder or a mapping inside it is readable evidence that the process uses the copy.
            if held.starts_with(version_directory) {
                return true;
            }
        }
        // What: whether the kernel reports a lock held on a file inside this copy.
        // Why: a locked file is used by someone even when no path of the copy appears in a readable record.
        return a_locked_file_lies_in(version_directory, &self.held_locks);
    }

    /// What:
    /// The answer one read of the process table and the lock table gives.
    /// Why:
    /// One place holds both lists,
    /// so the answer is built from what the pass actually read and nowhere else,
    /// and a global read that failed keeps every copy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static ofWith(paths, locks, keepsEveryCopy): WhatTheRunningProcessesHold { return { pathsAProcessHolds: paths, heldLocks: locks, keepsEveryCopy }; }
    /// ```
    pub(in crate::toolchain) fn of_with(
        paths_a_process_holds: Vec<PathBuf>,
        held_locks: Vec<HeldLock>,
        keeps_every_copy: bool,
    ) -> Self {
        return Self {
            paths_a_process_holds,
            held_locks,
            keeps_every_copy,
        };
    }
}

/// What:
/// One answer for a whole pass,
/// built by a control that names the evidence instead of reading this machine's tables.
/// Why:
/// No disposable fixture can hide a process's record or hold a lock from a real process on another account,
/// so a control hands the pass the answer such a state would give and holds the pass to its rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aScanAControlNamed(paths: string[], locks: HeldLock[]): WhatTheRunningProcessesHold
/// ```
#[cfg(test)]
pub(in crate::toolchain) fn a_scan_a_control_named(
    paths_a_process_holds: Vec<PathBuf>,
    held_locks: Vec<HeldLock>,
) -> WhatTheRunningProcessesHold {
    // What: the answer a control named, in the shape the read gives it.
    // Why: the pass asks this value the same question it asks a read of the real tables.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { pathsAProcessHolds: paths, heldLocks: locks };
    // ```
    return WhatTheRunningProcessesHold::of_with(paths_a_process_holds, held_locks, false);
}

/// What:
/// The answer of a scan in which this account holds no readable evidence about any copy.
/// Why:
/// A case that drives a pass would otherwise judge it by whichever processes this account happens to be running,
/// so naming this answer turns such a case's verdict on the case's own state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aScanThatHoldsNothing(): WhatTheRunningProcessesHold
/// ```
#[cfg(test)]
pub(in crate::toolchain) fn a_scan_that_holds_nothing() -> WhatTheRunningProcessesHold {
    // What: no path and no lock at all, so no copy is kept by this answer.
    // Why: a case that stages its own state starts from no evidence of another process.
    return a_scan_a_control_named(Vec::new(), Vec::new());
}
