//! What:
//!  The two mount calls the staged-folder recovery makes:
//!  the clone's own mount taken down there and then the bind,
//!  and the bind left over an empty folder unbound.
//! Why:
//!  The design gives the recovery two states to finish and one call for each
//!  (`doc/decision/cli-git-zfs-staging-under-cache.md`,
//!  "How a later sweep finishes an unmount"),
//!  and both calls prove nothing stands before they answer
//!  (`staged_unmount_recovery_reads::prove_nothing_stands`),
//!  so a mount that stayed is refused rather than reported as finished.
//!  The calls sit above the reads and below the turn,
//!  which is the one order of the four files that holds no loop
//!  (`AGENTS.md`,
//! rule `LYF`).
//! In TS you'd write (pseudocode):
//! ```ts
//! const finished = unmountTheCloneThere(sweep, record, folder, slot);
//! const removed = unbindTheLeftover(sweep, record, folder, slot, cloneMountId);
//! ```

use super::staged_unmount_held::{
    HeldOutcome,
    HeldUnmount,
    unmount_the_staged_mount,
};
use super::staged_unmount_recovery_outcome::{
    RecoveryOutcome,
    StagedSweep,
};
use super::staged_unmount_recovery_reads::prove_nothing_stands;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::StagedFolderRecord;
use std::path::Path;

/// Module tag for diagnostics,
/// which names the call this file's first logged answer belongs to.
const CLONE_THERE_TAG: &str = "stagedUnmountCloneThere";

/// Diagnostic tag for the live mount check after recovery has cleared the stage.
const SLOT_TAG: &str = "afterTheStageIsClear";

/// What:
///  The clone's own mount taken down there and then the bind,
///  with the transition proved before the answer.
/// Why:
///  The pair's calls are `unmount_the_staged_mount`'s,
///  which checks the topmost mount before each call and the transition after it,
///  and the proof that nothing is left on the folder is this route's,
///  so a mount the account stacked in the gap is refused rather than reported as finished.
/// In TS you'd write (pseudocode):
/// ```ts
/// const finished = unmountTheCloneThere(sweep, record, folder, slot);
/// ```
pub(super) fn unmount_the_clone_there(
    sweep: &StagedSweep<'_>,
    record: &StagedFolderRecord,
    folder: &std::fs::File,
    slot: &Path,
) -> RecoveryOutcome {
    let outcome: HeldOutcome = unmount_the_staged_mount(&HeldUnmount {
        cache: sweep.cache,
        folder,
        name: record.component.as_str(),
        clone_source: record.dataset.as_str(),
        calls: sweep.calls,
    });
    let (clone_mount, bind_mount): (u64, u64) = match outcome {
        HeldOutcome::Unmounted {
            clone_mount,
            bind_mount,
        } => (clone_mount, bind_mount),
        HeldOutcome::Retained {
            step,
            said,
            ..
        } => {
            return RecoveryOutcome::Refused {
                step,
                said,
            };
        }
    };
    debug(
        CLONE_THERE_TAG,
        format!(
            "the staged unmount took mount {clone_mount} and the bind {bind_mount} down; this is `{}`",
            record.dataset
        )
        .as_str(),
    );
    return match prove_nothing_stands(sweep, record.component.as_str()) {
        Ok(()) => after_the_stage_is_clear(sweep, record, slot, clone_mount, true),
        Err(refused) => refused,
    };
}

/// What:
///  The bind left over the folder unbound,
///  with the folder proved empty before the answer.
/// Why:
///  An interrupted removal that had already put its clone back leaves the bind
///  standing over a folder nothing is mounted in,
///  and the next turn binds that folder again,
///  so the leftover is taken down and the empty folder is what the turn then binds.
///  Whether the clone stands at its slot decides between the two answers:
///  a turn still has to unmount and bind,
/// or nothing is left to do.
/// In TS you'd write (pseudocode):
/// ```ts
/// const removed = unbindTheLeftover(sweep, record, folder, slot, cloneMountId);
/// ```
pub(super) fn unbind_the_leftover(
    sweep: &StagedSweep<'_>,
    record: &StagedFolderRecord,
    folder: &std::fs::File,
    slot: &Path,
    clone_mount_id: u64,
) -> RecoveryOutcome {
    if let Err(refusal) = sweep.calls.unmount_top(folder) {
        return RecoveryOutcome::Refused {
            step: String::from(refusal.call.word()),
            said: refusal.message("the leftover bind could not be unbound"),
        };
    }
    if let Err(refused) = prove_nothing_stands(sweep, record.component.as_str()) {
        return refused;
    }
    return after_the_stage_is_clear(sweep, record, slot, clone_mount_id, true);
}

/// What:
///  Check the worktree path before treating an empty staging folder as a completed unmount.
/// Why:
///  A cancellation can put the clone back at its slot and leave the staging record on disk.
///  In that case the full slot checks and the holder scan must run again.
///  A mount table row alone never authorizes a mount operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rows = mounts.filter(row => row.path === slot);
/// if (rows.length === 0) return finished(mountId);
/// if (!isSingleCloneRoot(rows, record)) return refused();
/// return removedBind ? bindRemoved : notStaged;
/// ```
pub(super) fn after_the_stage_is_clear(
    sweep: &StagedSweep<'_>,
    record: &StagedFolderRecord,
    slot: &Path,
    clone_mount_id: u64,
    removed_bind: bool,
) -> RecoveryOutcome {
    let table: Vec<MountFacts> = match sweep.calls.mount_table() {
        Ok(table) => table,
        Err(refusal) => {
            return RecoveryOutcome::Refused {
                step: String::from(refusal.call.word()),
                said: refusal.message("the recovery could not read this process's mount table"),
            };
        }
    };
    let mut at_slot: Vec<&MountFacts> = Vec::new();
    for facts in &table {
        if facts.mount_point == slot {
            at_slot.push(facts);
        }
    }
    let Some(standing) = at_slot.first().copied() else {
        debug(
            SLOT_TAG,
            format!(
                "the staging folder and slot `{}` have no mount",
                slot.display()
            )
            .as_str(),
        );
        return RecoveryOutcome::Finished {
            mount_id: clone_mount_id,
        };
    };
    if at_slot.len() > 1
        || standing.source != record.dataset
        || standing.filesystem_type != "zfs"
        || standing.root != Path::new("/")
    {
        return RecoveryOutcome::Refused {
            step: String::from("recovery-slot"),
            said: format!(
                "the staging folder is clear but the mounts at `{}` do not show a single ZFS root of `{}`. Check the slot with `findmnt` before retrying. No unmount is confirmed",
                slot.display(),
                record.dataset,
            ),
        };
    }
    debug(
        SLOT_TAG,
        format!(
            "the clone `{}` is at `{}`, so its unmount still needs a fresh holder scan and slot check",
            record.dataset,
            slot.display(),
        )
        .as_str(),
    );
    return if removed_bind {
        RecoveryOutcome::BindRemoved
    } else {
        RecoveryOutcome::NotStaged
    };
}
