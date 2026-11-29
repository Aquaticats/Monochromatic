//! What:
//! Test-only switches that make one named step fail once,
//! on the thread that set them.
//! Why:
//! Review finding (4c):
//! rollback and finalization failures must be provoked deterministically,
//! also by a process that ignores
//! directory permissions (a root user),
//! so the refusal-precedence tests do not skip.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // failpoints.ts (test builds only)
//! export function arm(point: 'restore' | 'finish'): void
//! export function fires(point: 'restore' | 'finish'): boolean  // true once after arm
//! ```

// What:     `use path::Name;` imports names from another module or crate so they can be used unqualified in this file. `::` separates the path segments; `{A, B}` imports several names at once.
// Why:      The code below names these items directly instead of spelling their full paths each time.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Name } from './module.ts';
// ```
/// Imports `std::cell::Cell` for this file.
use std::cell::Cell;
/// Imports `std::cell::RefCell` for the path-targeted switches.
use std::cell::RefCell;
/// Imports `std::path::Path` for the path-targeted switches.
use std::path::Path;

thread_local! {
    /// Whether the next lockfile restore on this thread fails.
    static RESTORE: Cell<bool> = const { Cell::new(false) };
    /// Whether the next journal finalization on this thread fails.
    static FINISH: Cell<bool> = const { Cell::new(false) };
    /// Whether the next journal cleanup after a durable completion on this thread fails.
    static FINISH_CLEANUP: Cell<bool> = const { Cell::new(false) };
    /// Whether the next durability barrier of a recovery on this thread fails.
    static RECOVER_DURABILITY: Cell<bool> = const { Cell::new(false) };
    static OUTPUT_FILE_SYNC: Cell<bool> = const { Cell::new(false) };
    static RECORD_SHORT_WRITE: Cell<bool> = const { Cell::new(false) };
    static OUTPUT_DIRECTORY_SYNC: Cell<bool> = const { Cell::new(false) };
    /// Whether the next use of this step on this thread fails.
    static ACKNOWLEDGEMENT_PUBLISH: Cell<bool> = const { Cell::new(false) };
    /// Whether the next use of this step on this thread fails.
    static ACKNOWLEDGEMENT_DURABILITY: Cell<bool> = const { Cell::new(false) };
    /// Whether the next sync of the acknowledgement file by a reader on this thread fails.
    static ACKNOWLEDGEMENT_FILE_SYNC: Cell<bool> = const { Cell::new(false) };
    /// Whether the next sync of the directory that lists the acknowledgement,
    /// by a reader on this thread,
    /// fails.
    static ACKNOWLEDGEMENT_DIRECTORY_SYNC: Cell<bool> = const { Cell::new(false) };
    /// Whether the next wait for a killed discovery program on this thread fails with an error.
    static REAP_ERROR: Cell<bool> = const { Cell::new(false) };
    /// Whether the next sync of a file that is about to be published whole,
    /// on this thread,
    /// fails.
    static PUBLICATION_FILE_SYNC: Cell<bool> = const { Cell::new(false) };
    /// Whether the next stop of a scope on this thread finds a member that survives every signal until its deadline.
    static CONTAINMENT_SURVIVOR: Cell<bool> = const { Cell::new(false) };
    /// Whether the next stop of a scope misses every member with its kill and its signals.
    static CONTAINMENT_UNKILLABLE_MEMBER: Cell<bool> = const { Cell::new(false) };
    /// Whether the next use of this step on this thread fails.
    static RECORD_SYNC: Cell<bool> = const { Cell::new(false) };
    /// Whether the next use of this step on this thread fails.
    static RECORD_WRITE: Cell<bool> = const { Cell::new(false) };
    /// Whether the next use of this step on this thread fails.
    static REAP_STUCK: Cell<bool> = const { Cell::new(false) };
    /// Whether the next use of this step on this thread fails.
    static COMPLETION_SYNC: Cell<bool> = const { Cell::new(false) };
    /// Whether the next use of this step on this thread fails.
    static JOURNAL_DIRECTORY_SYNC: Cell<bool> = const { Cell::new(false) };
    /// Whether the next use of this step on this thread fails.
    static JOURNAL_PARENT_SYNC: Cell<bool> = const { Cell::new(false) };
    /// Whether the next use of this step on this thread fails.
    static COMPLETION_RENAME: Cell<bool> = const { Cell::new(false) };
    /// Whether the next use of this step on this thread fails.
    static LISTING_ENTRY_NOT_FOUND: Cell<bool> = const { Cell::new(false) };
    /// Whether the next use of this step on this thread fails.
    static LISTING_INSPECTION: Cell<bool> = const { Cell::new(false) };
    /// Whether the next use of this step on this thread fails.
    static LISTING_ITERATION: Cell<bool> = const { Cell::new(false) };
    /// Whether the next use of this step on this thread fails.
    static LISTING_OPEN: Cell<bool> = const { Cell::new(false) };
    /// Whether the next use of this step on this thread fails.
    static CONTAINMENT_STOP_STUCK: Cell<bool> = const { Cell::new(false) };
    /// Whether the next use of this step on this thread fails.
    static CONTAINMENT_STOP_ERROR: Cell<bool> = const { Cell::new(false) };
    /// Whether the next use of this step on this thread fails.
    static CONTAINMENT_INSPECTION: Cell<bool> = const { Cell::new(false) };
    /// Whether the next listing a stop's report makes on this thread finds the scope's own directory gone.
    static CONTAINMENT_SCOPE_GONE_AT_LISTING: Cell<bool> = const { Cell::new(false) };
    /// Whether the next listing a stop's report makes on this thread reads no member of any group.
    static CONTAINMENT_LISTING_FINDS_NO_MEMBER: Cell<bool> = const { Cell::new(false) };
    /// How many deadline checks the next listing's own clock lets pass before it reads as past its deadline,
    /// when a control
    /// armed one (`arm_listing_clock_after_checks`),
    /// or `None` on an ordinary run.
    static LISTING_CLOCK_CHECKS: Cell<Option<usize>> = const { Cell::new(None) };
    /// The one directory whose next listing on this thread refuses one entry by name,
    /// when a control armed one,
    /// or `None` on an ordinary run.
    static LISTING_FAILS_AT_OF: RefCell<Option<(std::path::PathBuf, std::ffi::OsString)>> =
        const { RefCell::new(None) };
    /// The one dependency-information file whose next read on this thread has one byte appended to it while it is read,
    /// when a control armed one,
    /// or `None` on an ordinary run.
    static FILE_CHANGES_WHILE_READ: RefCell<Option<std::path::PathBuf>> = const { RefCell::new(None) };
    /// How many trees the idle-trees pass has read and how many it must read before the clock reads as past its deadline,
    /// when a control armed the clock (`arm_lean_clock_after_trees`),
    /// or `None` on an ordinary run.
    static LEAN_CLOCK_TREES: Cell<Option<(usize, usize)>> = const { Cell::new(None) };
    /// Whether the next member a listing reads has ended by the time its threads are read.
    static CONTAINMENT_MEMBER_ENDED_AT_READ: Cell<bool> = const { Cell::new(false) };
    /// Whether the next look at a run's scope on this thread answers the leftover state of issue 6578,
    /// an empty group that no process was ever counted in,
    /// which a run of a real program cannot leave.
    static RETIRE_SEES_STUCK_SCOPE: Cell<bool> = const { Cell::new(false) };
    /// Whether the next check of an absent scope's absence on this thread fails,
    /// as it does when this process sees another cgroup namespace or mount than the one the scope was planned in.
    static ABSENCE_UNVERIFIABLE: Cell<bool> = const { Cell::new(false) };
    /// Whether the next publication of a journal's durable completion marker on this thread fails.
    static FINISH_COMPLETION: Cell<bool> = const { Cell::new(false) };
    /// The one output file whose next data barrier on this thread fails,
    /// or `None`.
    static OUTPUT_FILE_SYNC_OF: RefCell<Option<std::path::PathBuf>> = const { RefCell::new(None) };
    /// The one output file whose next directory barrier on this thread fails,
    /// or `None`.
    static OUTPUT_DIRECTORY_SYNC_OF: RefCell<Option<std::path::PathBuf>> = const { RefCell::new(None) };
    /// The target whose preservation link fails on every candidate name on this thread,
    /// or `None`.
    static KEEP_LINK_OF: RefCell<Option<std::path::PathBuf>> = const { RefCell::new(None) };
}

/// The steps that can be made to fail.
#[derive(Clone, Copy, Debug)]
pub enum Point {
    /// The restore of lockfiles after a failed or refused step.
    Restore,
    /// The forcing of a transaction's outputs to disk before its completion marker.
    FinishDurability,
    /// The removal of a transaction's journal after the completion marker was made durable.
    FinishCleanup,
    /// The forcing of live files to disk before a recovery deletes the durable copies that made them recoverable.
    RecoverDurability,
    /// The sync of an output file inside `make_durable`,
    /// the real barrier that finishing and recovery use for lockfiles and manifests.
    OutputFileSync,
    /// The write of a containment record is cut short:
    /// only the first half of the line reaches the file.
    RecordShortWrite,
    /// The sync of the directory that lists an output file inside `make_durable`.
    OutputDirectorySync,
    /// The publication of an acknowledgement fails before it is visible.
    AcknowledgementPublish,
    /// The sync that makes an acknowledgement durable fails.
    AcknowledgementDurability,
    /// The sync of the acknowledgement file by a reader (a recovery) fails.
    AcknowledgementFileSync,
    /// The sync of the directory that lists the acknowledgement,
    /// by a reader (a recovery),
    /// fails.
    AcknowledgementDirectorySync,
    /// The sync of a new journal's own directory,
    /// at the end of beginning a transaction,
    /// fails.
    JournalDirectorySync,
    /// The sync of the directory that lists a new journal,
    /// at the end of beginning a transaction,
    /// fails.
    JournalParentSync,
    /// The wait for a killed discovery program reports an error instead of a status.
    ReapError,
    /// The sync of the temporary file of an atomic publication (the writer's side of an acknowledgement) fails.
    PublicationFileSync,
    /// The sync that makes a containment record durable fails.
    RecordSync,
    /// The write of a containment record fails.
    RecordWrite,
    /// The reaping of a direct child reports that it could not be reaped within its bound.
    ReapStuck,
    /// The sync of the directory that lists the completion marker fails (after the real rename).
    CompletionSync,
    /// The rename that publishes the completion marker fails (the real rename is not made).
    CompletionRename,
    /// The examination of the second entry of the journal directory reports that it vanished.
    ListingEntryNotFound,
    /// The examination of the second entry of the journal directory fails.
    ListingInspection,
    /// The reading of the second entry of the journal directory fails.
    ListingIteration,
    /// The opening of the journal directory for listing fails.
    ListingOpen,
    /// The stop of a scope reports that a member could not be stopped within the bound.
    ContainmentStopStuck,
    /// The stop of a scope after the program started finds a member that survives every signal:
    /// the stop runs its real loop to its
    /// deadline and then reports that the member could not be stopped.
    ContainmentSurvivor,
    /// The stop of a scope after the program started fails with an error.
    ContainmentStopError,
    /// The kill of a scope and every signal the stop sends miss its members,
    /// so a real member is alive when the bound passes:
    /// what a member in an uninterruptible wait does on a loaded host,
    /// which no signal can end (issue 6528).
    ContainmentUnkillableMember,
    /// The listing of the members of a scope after the program started fails.
    ContainmentInspection,
    /// The member a listing reads has ended by the time its threads are read:
    /// the kernel takes a process out of `cgroup.procs` and out of `populated` at its last thread's end,
    /// so a member can only be read as one that has ended in the window between the read of the list and the read of its
    /// threads,
    /// which nothing outside a test build can hold a process in.
    ContainmentMemberEndedAtRead,
    /// The listing a stop's report makes finds the scope's own directory gone,
    /// as it is when the scope is removed between the last `populated` read and the listing:
    /// a window too short to produce from outside,
    /// because a removal before that read makes the stop report the scope empty at once.
    ContainmentScopeGoneAtListing,
    /// The listing a stop's report makes reads no member of any group,
    /// as it does when the scope's last member leaves between the kernel's last `populated` read and the listing:
    /// a window too short to produce from outside,
    /// because a member that leaves before that read makes the scope read unpopulated and the stop report it empty at
    /// once.
    ContainmentListingFindsNoMember,
    /// The look at a run's scope answers the leftover state of issue 6578:
    /// an empty group that no process was ever counted in,
    /// which cannot be produced from outside,
    /// because a scope whose control group has held a process keeps that count for its life.
    RetireSeesStuckScope,
    /// The check that makes an absent scope's absence readable as emptiness fails,
    /// as it does when this process sees another cgroup namespace or mount than the scope was planned in.
    AbsenceUnverifiable,
    /// The publication of a journal's durable completion marker (the rename to its done name and the sync of the directory that lists it).
    FinishCompletion,
}

/// What:
/// `pub fn arm_output_file_sync_of(path: &Path)` makes the next data barrier of exactly this file on this thread fail.
/// Why:
/// A one-shot `OutputFileSync` fails at whichever output the run reaches first (the lockfile),
/// so a barrier that is
/// skipped for the manifest alone stays green (sixth certification pass,
/// group 5).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function armOutputFileSyncOf(path: string): void
/// ```
pub fn arm_output_file_sync_of(path: &Path) {
    OUTPUT_FILE_SYNC_OF.with(|slot| {
        *slot.borrow_mut() = Some(path.to_path_buf());
    });
}

/// What:
/// `pub fn arm_output_directory_sync_of(path: &Path)` makes the next directory barrier of the file's parent on this thread fail
/// (the barrier `make_durable` runs for that file).
/// Why:
/// The directory barrier of one named output must fail on its own,
/// without the lockfile's barrier failing first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function armOutputDirectorySyncOf(path: string): void
/// ```
pub fn arm_output_directory_sync_of(path: &Path) {
    OUTPUT_DIRECTORY_SYNC_OF.with(|slot| {
        *slot.borrow_mut() = Some(path.to_path_buf());
    });
}

/// What:
/// `pub(crate) fn output_file_sync_of(path: &Path) -> bool` says whether this file's data barrier was armed,
/// and disarms it.
/// Why:
/// The fault reaches the named file only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function outputFileSyncOf(path: string): boolean
/// ```
pub(crate) fn output_file_sync_of(path: &Path) -> bool {
    return OUTPUT_FILE_SYNC_OF.with(|slot| {
        let mut pending = slot.borrow_mut();
        let matches: bool = pending.as_deref() == Some(path);
        if matches {
            *pending = None;
        }
        return matches;
    });
}

/// What:
/// `pub(crate) fn output_directory_sync_of(path: &Path) -> bool` says whether this file's directory barrier was armed,
/// and disarms it.
/// Why:
/// The fault reaches the named file's directory only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function outputDirectorySyncOf(path: string): boolean
/// ```
pub(crate) fn output_directory_sync_of(path: &Path) -> bool {
    return OUTPUT_DIRECTORY_SYNC_OF.with(|slot| {
        let mut pending = slot.borrow_mut();
        let matches: bool = pending.as_deref() == Some(path);
        if matches {
            *pending = None;
        }
        return matches;
    });
}

/// What:
/// `pub(crate) fn path_targets_armed() -> (bool, bool)` reports whether a data barrier and a directory barrier are still waiting for
/// their file on this thread.
/// Why:
/// A test must show that the targeted fault was reached,
/// not only that the run failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pathTargetsArmed(): [boolean, boolean]
/// ```
pub(crate) fn path_targets_armed() -> (bool, bool) {
    let file: bool = OUTPUT_FILE_SYNC_OF.with(|slot| {
        return slot.borrow().is_some();
    });
    let directory: bool = OUTPUT_DIRECTORY_SYNC_OF.with(|slot| {
        return slot.borrow().is_some();
    });
    return (file, directory);
}

/// What:
/// `pub fn arm_keep_link_of(target: &Path)` makes every preservation link for this target fail on this thread,
/// until it is disarmed.
/// Why:
/// The recovery's post-exchange schedule needs the preservation that follows a successful exchange to fail,
/// so the lockfile is already live while the root is treated as failed (sixth pass,
/// group 8).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function armKeepLinkOf(target: string): void
/// ```
pub fn arm_keep_link_of(target: &Path) {
    KEEP_LINK_OF.with(|slot| {
        *slot.borrow_mut() = Some(target.to_path_buf());
    });
}

/// What:
/// `pub fn disarm_keep_link()` forgets the target armed for a failing preservation link.
/// Why:
/// Every candidate name fails while it is armed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function disarmKeepLink(): void
/// ```
pub fn disarm_keep_link() {
    KEEP_LINK_OF.with(|slot| {
        *slot.borrow_mut() = None;
    });
}

/// What:
/// `pub(crate) fn keep_link_of(target: &Path) -> bool` says whether preservation links for this target were armed.
/// Why:
/// The fault stays armed for every candidate name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function keepLinkOf(target: string): boolean
/// ```
pub(crate) fn keep_link_of(target: &Path) -> bool {
    return KEEP_LINK_OF.with(|slot| {
        return slot.borrow().as_deref() == Some(target);
    });
}

/// What:
/// `pub fn arm(point: Point)` makes the next use of the step on this thread fail.
/// Why:
/// Tests provoke the failure without depending on permissions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function arm(point: Point): void
/// ```
pub fn arm(point: Point) {
    // What:     `match value { pattern => result, ... }` runs the arm whose pattern fits the value and binds the parts the pattern names. The compiler checks that every case is covered.
    // Why:      It separates the success and failure (or present and absent) cases explicitly, with no fall-through.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (kind) { case "a": ...; case "b": ...; }  // or a type-narrowing if/else
    // ```
    match point {
        // What:     `|a, b| body` is a closure, an anonymous function (a TS arrow function); `|_|` ignores its argument. Closures can use variables from the enclosing function.
        // Why:      Short callbacks for iterator steps, error conversion and lazy defaults stay next to where they are used.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // (a, b) => body
        // ```
        Point::Restore => RESTORE.with(|slot| {
            slot.set(true);
        }),
        // Closure `|slot|`: an anonymous function, like a TS arrow function.
        Point::FinishDurability => FINISH.with(|slot| {
            slot.set(true);
        }),
        Point::FinishCleanup => FINISH_CLEANUP.with(|slot| {
            slot.set(true);
        }),
        Point::RecoverDurability => RECOVER_DURABILITY.with(|slot| {
            slot.set(true);
        }),
        Point::OutputFileSync => OUTPUT_FILE_SYNC.with(|slot| {
            slot.set(true);
        }),
        Point::RecordShortWrite => RECORD_SHORT_WRITE.with(|slot| {
            slot.set(true);
        }),
        Point::OutputDirectorySync => OUTPUT_DIRECTORY_SYNC.with(|slot| {
            slot.set(true);
        }),
        Point::AcknowledgementPublish => ACKNOWLEDGEMENT_PUBLISH.with(|slot| {
            slot.set(true);
        }),
        Point::AcknowledgementDurability => ACKNOWLEDGEMENT_DURABILITY.with(|slot| {
            slot.set(true);
        }),
        Point::AcknowledgementFileSync => ACKNOWLEDGEMENT_FILE_SYNC.with(|slot| {
            slot.set(true);
        }),
        Point::AcknowledgementDirectorySync => ACKNOWLEDGEMENT_DIRECTORY_SYNC.with(|slot| {
            slot.set(true);
        }),
        Point::JournalDirectorySync => JOURNAL_DIRECTORY_SYNC.with(|slot| {
            slot.set(true);
        }),
        Point::JournalParentSync => JOURNAL_PARENT_SYNC.with(|slot| {
            slot.set(true);
        }),
        Point::ContainmentSurvivor => CONTAINMENT_SURVIVOR.with(|slot| {
            slot.set(true);
        }),
        Point::ContainmentUnkillableMember => CONTAINMENT_UNKILLABLE_MEMBER.with(|slot| {
            slot.set(true);
        }),
        Point::ReapError => REAP_ERROR.with(|slot| {
            slot.set(true);
        }),
        Point::PublicationFileSync => PUBLICATION_FILE_SYNC.with(|slot| {
            slot.set(true);
        }),
        Point::RecordSync => RECORD_SYNC.with(|slot| {
            slot.set(true);
        }),
        Point::RecordWrite => RECORD_WRITE.with(|slot| {
            slot.set(true);
        }),
        Point::ReapStuck => REAP_STUCK.with(|slot| {
            slot.set(true);
        }),
        Point::CompletionSync => COMPLETION_SYNC.with(|slot| {
            slot.set(true);
        }),
        Point::CompletionRename => COMPLETION_RENAME.with(|slot| {
            slot.set(true);
        }),
        Point::ListingEntryNotFound => LISTING_ENTRY_NOT_FOUND.with(|slot| {
            slot.set(true);
        }),
        Point::ListingInspection => LISTING_INSPECTION.with(|slot| {
            slot.set(true);
        }),
        Point::ListingIteration => LISTING_ITERATION.with(|slot| {
            slot.set(true);
        }),
        Point::ListingOpen => LISTING_OPEN.with(|slot| {
            slot.set(true);
        }),
        Point::ContainmentStopStuck => CONTAINMENT_STOP_STUCK.with(|slot| {
            slot.set(true);
        }),
        Point::ContainmentStopError => CONTAINMENT_STOP_ERROR.with(|slot| {
            slot.set(true);
        }),
        Point::ContainmentInspection => CONTAINMENT_INSPECTION.with(|slot| {
            slot.set(true);
        }),
        Point::ContainmentMemberEndedAtRead => CONTAINMENT_MEMBER_ENDED_AT_READ.with(|slot| {
            slot.set(true);
        }),
        Point::ContainmentScopeGoneAtListing => CONTAINMENT_SCOPE_GONE_AT_LISTING.with(|slot| {
            slot.set(true);
        }),
        Point::ContainmentListingFindsNoMember => {
            CONTAINMENT_LISTING_FINDS_NO_MEMBER.with(|slot| {
                slot.set(true);
            })
        }
        Point::RetireSeesStuckScope => RETIRE_SEES_STUCK_SCOPE.with(|slot| {
            slot.set(true);
        }),
        Point::AbsenceUnverifiable => ABSENCE_UNVERIFIABLE.with(|slot| {
            slot.set(true);
        }),
        Point::FinishCompletion => FINISH_COMPLETION.with(|slot| {
            slot.set(true);
        }),
    }
}

/// What:
/// `pub fn fires(point: Point) -> bool` says whether the step was armed,
/// and disarms it.
/// Why:
/// Each arming fails exactly one use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function fires(point: Point): boolean
/// ```
pub fn fires(point: Point) -> bool {
    // `match`: picks the arm whose pattern fits the value.
    return match point {
        Point::Restore => RESTORE.with(Cell::take),
        Point::FinishDurability => FINISH.with(Cell::take),
        Point::FinishCleanup => FINISH_CLEANUP.with(Cell::take),
        Point::RecoverDurability => RECOVER_DURABILITY.with(Cell::take),
        Point::OutputFileSync => OUTPUT_FILE_SYNC.with(Cell::take),
        Point::RecordShortWrite => RECORD_SHORT_WRITE.with(Cell::take),
        Point::OutputDirectorySync => OUTPUT_DIRECTORY_SYNC.with(Cell::take),
        Point::AcknowledgementPublish => ACKNOWLEDGEMENT_PUBLISH.with(Cell::take),
        Point::AcknowledgementDurability => ACKNOWLEDGEMENT_DURABILITY.with(Cell::take),
        Point::AcknowledgementFileSync => ACKNOWLEDGEMENT_FILE_SYNC.with(Cell::take),
        Point::AcknowledgementDirectorySync => ACKNOWLEDGEMENT_DIRECTORY_SYNC.with(Cell::take),
        Point::JournalDirectorySync => JOURNAL_DIRECTORY_SYNC.with(Cell::take),
        Point::JournalParentSync => JOURNAL_PARENT_SYNC.with(Cell::take),
        Point::ContainmentSurvivor => CONTAINMENT_SURVIVOR.with(Cell::take),
        Point::ContainmentUnkillableMember => CONTAINMENT_UNKILLABLE_MEMBER.with(Cell::take),
        Point::ReapError => REAP_ERROR.with(Cell::take),
        Point::PublicationFileSync => PUBLICATION_FILE_SYNC.with(Cell::take),
        Point::RecordSync => RECORD_SYNC.with(Cell::take),
        Point::RecordWrite => RECORD_WRITE.with(Cell::take),
        Point::ReapStuck => REAP_STUCK.with(Cell::take),
        Point::CompletionSync => COMPLETION_SYNC.with(Cell::take),
        Point::CompletionRename => COMPLETION_RENAME.with(Cell::take),
        Point::ListingEntryNotFound => LISTING_ENTRY_NOT_FOUND.with(Cell::take),
        Point::ListingInspection => LISTING_INSPECTION.with(Cell::take),
        Point::ListingIteration => LISTING_ITERATION.with(Cell::take),
        Point::ListingOpen => LISTING_OPEN.with(Cell::take),
        Point::ContainmentStopStuck => CONTAINMENT_STOP_STUCK.with(Cell::take),
        Point::ContainmentStopError => CONTAINMENT_STOP_ERROR.with(Cell::take),
        Point::ContainmentInspection => CONTAINMENT_INSPECTION.with(Cell::take),
        Point::ContainmentMemberEndedAtRead => CONTAINMENT_MEMBER_ENDED_AT_READ.with(Cell::take),
        Point::ContainmentScopeGoneAtListing => CONTAINMENT_SCOPE_GONE_AT_LISTING.with(Cell::take),
        Point::ContainmentListingFindsNoMember => {
            CONTAINMENT_LISTING_FINDS_NO_MEMBER.with(Cell::take)
        }
        Point::RetireSeesStuckScope => RETIRE_SEES_STUCK_SCOPE.with(Cell::take),
        Point::AbsenceUnverifiable => ABSENCE_UNVERIFIABLE.with(Cell::take),
        Point::FinishCompletion => FINISH_COMPLETION.with(Cell::take),
    };
}

/// What:
/// `pub(crate) fn arm_listing_clock_after_checks(checks: usize)` makes the next listing's own clock let this many deadline
/// checks pass,
/// and read as past its deadline from then on.
/// Why:
/// The listing's bound cannot be reached from outside without a scope of thousands of threads or a read that stalls in the
/// kernel (`AGENTS.md` rule `NLG` bans the first and no test can produce the second),
/// so a control owns the clock instead:
/// two checks cut the listing before it reads one member,
/// and three cut it after the first member of a group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function armListingClockAfterChecks(checks: number): void
/// ```
pub(crate) fn arm_listing_clock_after_checks(checks: usize) {
    LISTING_CLOCK_CHECKS.with(|slot| {
        slot.set(Some(checks));
    });
}

/// What:
/// `pub(crate) fn take_listing_clock() -> Option<usize>` takes the count a control armed,
/// and `None` when none was armed.
/// Why:
/// The listing takes the count once when it starts,
/// so one arm reaches one listing and a listing that never used it cannot arm the next one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function takeListingClock(): number | undefined
/// ```
pub(crate) fn take_listing_clock() -> Option<usize> {
    return LISTING_CLOCK_CHECKS.with(Cell::take);
}

/// What:
/// `pub fn arm_listing_that_fails_at(directory: &Path, entry: &OsStr)` makes the next listing of exactly this directory on this
/// thread report an error at this entry's name instead of the entry,
/// as a listing that fails part of the way does.
/// Why:
/// A listing that fails after some of its entries cannot be produced from outside a test build:
/// the entries come from a directory whose modes a plain user can set, and setting them refuses the whole listing rather than
/// a part of it.
/// The arm names the entry so the control knows which files were read before the failure, which the file system's own listing
/// order would not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function armListingThatFailsAt(directory: string, entry: string): void
/// ```
pub fn arm_listing_that_fails_at(
    directory: &Path,
    entry: &std::ffi::OsStr,
) {
    LISTING_FAILS_AT_OF.with(|slot| {
        *slot.borrow_mut() = Some((directory.to_path_buf(), entry.to_os_string()));
    });
}

/// What:
/// `pub(crate) fn listing_that_fails_at(directory: &Path) -> Option<std::ffi::OsString>` takes the entry a control armed for this
/// directory,
/// and `None` when none was armed for it.
/// Why:
/// The arm reaches one listing of one directory and no other,
/// so a reader that lists many directories cannot be refused by accident.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function listingThatFailsAt(directory: string): string | undefined
/// ```
pub(crate) fn listing_that_fails_at(directory: &Path) -> Option<std::ffi::OsString> {
    return LISTING_FAILS_AT_OF.with(|slot| {
        let mut pending = slot.borrow_mut();
        let matches: bool = pending
            .as_ref()
            .is_some_and(|(armed, _entry)| return armed == directory);
        if !matches {
            return None;
        }
        return pending.take().map(|(_armed, entry)| return entry);
    });
}

/// What:
/// `pub fn arm_a_file_that_changes_while_it_is_read(path: &Path)` makes the next read of exactly this file on this thread append one
/// byte to it after the bytes were read and before their stamp is read again.
/// Why:
/// A build script rewriting a dependency-information file while the pass reads it cannot be timed from outside a test build,
/// and the reader has to answer that it did not read the file whole.
/// The arm writes to the file, so the control measures the read's own comparison rather than a flag beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function armAFileThatChangesWhileItIsRead(path: string): void
/// ```
pub fn arm_a_file_that_changes_while_it_is_read(path: &Path) {
    FILE_CHANGES_WHILE_READ.with(|slot| {
        *slot.borrow_mut() = Some(path.to_path_buf());
    });
}

/// What:
/// `pub(crate) fn change_the_file_during_its_read(path: &Path)` appends one byte to the file a control armed, and disarms it.
/// Why:
/// The change has to land between the read and the stamp that follows it, which is the only place the reader can see it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function changeTheFileDuringItsRead(path: string): void
/// ```
pub(crate) fn change_the_file_during_its_read(path: &Path) {
    let armed: Option<std::path::PathBuf> = FILE_CHANGES_WHILE_READ.with(|slot| {
        let mut pending = slot.borrow_mut();
        let matches: bool = pending.as_deref() == Some(path);
        if matches { return pending.take(); }
        return None;
    });
    let Some(armed) = armed else {
        return;
    };
    if let Ok(mut file) = std::fs::OpenOptions::new().append(true).open(&armed) {
        use std::io::Write;
        let _ = file.write_all(b" ");
    }
}

/// What:
/// `pub(crate) fn arm_lean_clock_after_trees(trees: usize)` makes the idle-trees pass's clock read as past its deadline once this many
/// trees have been read,
/// and `a_tree_was_read` counts them.
/// Why:
/// The deadline is an `Instant`, and no test can make one pass at a chosen point of a walk:
/// a pass that spends its deadline reading is the state Medium 2 of the alpha.22 read found,
/// and it must be reachable without a fixture of thousands of files.
/// Counting trees rather than deadline checks keeps the control independent of how many times a read asks the clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function armLeanClockAfterTrees(trees: number): void
/// ```
pub(crate) fn arm_lean_clock_after_trees(trees: usize) {
    LEAN_CLOCK_TREES.with(|slot| {
        slot.set(Some((0, trees)));
    });
}

/// What:
/// `pub(crate) fn disarm_lean_clock()` puts the idle-trees pass's clock back to the wall clock.
/// Why:
/// An armed clock reads as past its deadline for the rest of the thread,
/// so a control that runs a second pass has to put it back or it measures its own arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function disarmLeanClock(): void
/// ```
pub(crate) fn disarm_lean_clock() {
    LEAN_CLOCK_TREES.with(|slot| {
        slot.set(None);
    });
}

/// What:
/// `pub(crate) fn a_tree_was_read()` counts one more tree read by the pass whose clock a control armed.
/// Why:
/// It is the count the armed clock reads, and an unarmed clock counts nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function aTreeWasRead(): void
/// ```
pub(crate) fn a_tree_was_read() {
    LEAN_CLOCK_TREES.with(|slot| {
        if let Some((read, after)) = slot.get() {
            slot.set(Some((read + 1, after)));
        }
    });
}

/// What:
/// `pub(crate) fn lean_clock_has_moved() -> Option<bool>` says whether a control's clock reads as past its deadline,
/// and `None` when no control armed one.
/// Why:
/// The idle-trees pass's deadline asks this before it asks the wall clock,
/// so one arm moves the whole pass's clock and no other pass of the same test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function leanClockHasMoved(): boolean | undefined
/// ```
pub(crate) fn lean_clock_has_moved() -> Option<bool> {
    return LEAN_CLOCK_TREES.with(Cell::get).map(|(read, after)| {
        return read >= after;
    });
}

/// What:
/// `#[path = "failpoints_retire_reads.rs"] pub(crate) mod retire_reads;` declares the switches of the last look at a run's
/// scope from the file beside this one,
/// which the `#[path]` names because a module declared here would otherwise be looked for in `src/failpoints/`.
/// Why:
/// This file has no code line left (`rust/max-lines`,
/// 300),
/// and those three switches are the look's own reads rather than another step's one-shot failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // retire-reads.failpoints.ts, imported by the module that declares this one
/// ```
#[path = "failpoints_retire_reads.rs"]
pub(crate) mod retire_reads;
