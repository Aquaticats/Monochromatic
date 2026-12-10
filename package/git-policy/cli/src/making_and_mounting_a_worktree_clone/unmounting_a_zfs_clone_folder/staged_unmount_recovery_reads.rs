//! What:
//!  The reads the staged-folder recovery makes before it acts:
//!  what one reading answers with,
//!  what one mount is in words,
//!  the mount the folder's own name lands on,
//!  the proof that nothing stands there any more,
//!  and the answer a record this boot cannot act on leaves.
//! Why:
//!  Each of these is a read and nothing else,
//!  so they sit below the two files that make mount calls
//!  (`AGENTS.md`,
//! rule `LYF`),
//!  and the recovery's turn stays short enough to read whole
//!  (rule `MXL`).
//!  The one read the branch is chosen from is here rather than in the turn,
//!  because its reason is the defect issue 6673 measured:
//!  a mount keeps the number it was given when it was moved,
//!  so a row read ordered by number answers a mount that is not on top.
//! In TS you'd write (pseudocode):
//! ```ts
//! const top = theMountAtTheName(calls, cache, name);
//! const outcome = nothingToFinish(reading, folderPath, sweep, name);
//! ```

use super::staged_record_reading::RecordReading;
use super::staged_unmount_recovery_outcome::{
    RecoveryOutcome,
    StagedSweep,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_call_words::StagingCallRefusal;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls_contract::StagingCalls;
use std::ffi::OsStr;
use std::path::Path;

/// Module tag for diagnostics,
/// which names the read this file's one logged answer belongs to.
const TAG: &str = "stagedUnmountNothingToFinish";

/// The step a mount that stays after a call names,
/// which is the transition check every unmount in this route makes.
const POST_CALL_CHECK_STEP: &str = "post-call-check";

/// What:
///  The words a reading answers with,
///  so one line of the handler's log names which reader refused.
/// Why:
///  The recovery's own answer to the removal names a step and nothing else,
///  and a person reading the log needs the reader the record stopped at.
pub(super) fn reading_words(reading: &RecordReading) -> String {
    return match reading {
        RecordReading::Absent => String::from("absent: no staged-folder record stands"),
        RecordReading::Unrecorded {
            why,
        } => format!("unrecorded: {why}"),
        RecordReading::Void {
            reader,
            why,
        } => format!("void at {}: {why}", reader.step_word()),
        RecordReading::Refused {
            step,
            said,
        } => format!("refused at {step}: {said}"),
        RecordReading::Current {
            record,
            ..
        } => format!(
            "current for dataset `{}` with the folder component `{}`",
            record.dataset, record.component
        ),
    };
}

/// What:
///  One mount in words,
///  as the handler's log and a refusal say it.
/// Why:
///  A person compares the mount a name lands on with the clone's dataset and the
///  bind's source,
///  and the number and the root are what tell two mounts of one dataset apart.
pub(super) fn mount_words(facts: &MountFacts) -> String {
    return format!(
        "mount {} with source `{}` and root `{}`",
        facts.mount_id,
        facts.source,
        facts.root.display()
    );
}

/// What:
///  The mount the folder's own name lands on,
///  or nothing when that name resolves into the account's cache itself.
/// Why:
///  A mount keeps its number when it is moved,
///  and the kernel hands out the lowest free number,
///  so the largest number at a path is not the mount on top.
///  A clone moved onto the bind carries the number it was given at its slot,
///  and a row read ordered by number answered the bind while the clone stood on
///  it (issue 6673,
/// guest arm 1:
///  `id 310 parent 322` was the clone and `id 322 parent 72` the bind).
///  The kernel's own resolution is the answer this route's two unmount calls also
///  take,
///  so one read decides the branch and the calls act on the same mount.
///  The descriptor is dropped at once:
///  a descriptor on the clone's mount holds it busy.
/// In TS you'd write (pseudocode):
/// ```ts
/// const top = theMountAtTheName(calls, cache, 'monochromatic-git-policy-cli-staging-808');
/// ```
pub(super) fn the_mount_at_the_name(
    calls: &dyn StagingCalls,
    cache: &std::fs::File,
    name: &str,
) -> Result<Option<MountFacts>, StagingCallRefusal> {
    let held: std::fs::File = calls.open_by_name(cache, OsStr::new(name))?;
    let mount_id: u64 = calls.mount_id(&held)?;
    let cache_id: u64 = calls.mount_id(cache)?;
    let facts: Option<MountFacts> = if mount_id == cache_id {
        None
    } else {
        Some(calls.mount_facts(mount_id)?)
    };
    drop(held);
    return Ok(facts);
}

/// What:
///  The answer a record this boot cannot act on leaves,
///  which refuses when something stands on the folder and says nothing when
///  nothing does.
/// Why:
///  The design finishes a staged unmount only from a current record,
///  and a mount standing on the folder is a staged state whatever the record
///  says,
///  so the next turn's own read of the folder by name would refuse there with the
///  folder's step and never name the reader that answered instead.
///  A refusal here carries the reader's own step word,
///  which is what the receipt a person reads names,
///  and a folder nothing stands on is nothing staged and leaves the turn as it
///  was.
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = nothingToFinish(reading, folderPath, sweep, name);
/// ```
pub(super) fn nothing_to_finish(
    reading: &RecordReading,
    folder_path: &Path,
    sweep: &StagedSweep<'_>,
    name: &str,
) -> RecoveryOutcome {
    let top: Option<MountFacts> = match the_mount_at_the_name(sweep.calls, sweep.cache, name) {
        Ok(top) => top,
        Err(refusal) => {
            return RecoveryOutcome::Refused {
                step: String::from(refusal.call.word()),
                said: refusal.message(
                    "the staged-folder recovery could not read the mount the folder's name lands on",
                ),
            };
        }
    };
    let Some(facts) = top else {
        debug(
            TAG,
            format!(
                "the staged-folder record of `{}` reads `{}` and nothing stands on the folder, so the recovery finishes nothing",
                folder_path.display(),
                reading_words(reading)
            )
            .as_str(),
        );
        return RecoveryOutcome::NotStaged;
    };
    return RecoveryOutcome::Refused {
        step: String::from(reading.step_word()),
        said: format!(
            "the staged-folder record of `{}` reads `{}` and {} stands on that folder. The recovery finishes a staged unmount only from a current record, so nothing was unmounted and anything holding that mount is still there",
            folder_path.display(),
            reading_words(reading),
            mount_words(&facts)
        ),
    };
}

/// What:
///  Whether nothing stands on the folder any more,
///  which is what every `Finished` and `BindRemoved` answer owes.
/// Why:
///  An answer that says the clone and the bind are gone lets the next turn
///  open the folder by name and bind it again,
///  and a mount that stayed there is opened across nothing and refuses `EXDEV`
///  at the folder's own step,
///  which is the receipt issue 6673 is about.
///  So the same kernel read that chose the branch is made again after the call,
///  and a mount that stayed is named.
/// In TS you'd write (pseudocode):
/// ```ts
/// const nothingLeft = proveNothingStands(sweep, name);
/// ```
pub(super) fn prove_nothing_stands(
    sweep: &StagedSweep<'_>,
    name: &str,
) -> Result<(), RecoveryOutcome> {
    return match the_mount_at_the_name(sweep.calls, sweep.cache, name) {
        Ok(None) => Ok(()),
        Ok(Some(left)) => Err(RecoveryOutcome::Refused {
            step: String::from(POST_CALL_CHECK_STEP),
            said: format!(
                "the unmount returned and {} still stands on the staging folder, so the clone is not proved absent",
                mount_words(&left)
            ),
        }),
        Err(refusal) => Err(RecoveryOutcome::Refused {
            step: String::from(refusal.call.word()),
            said: refusal.message("the unmount's transition check could not read the folder"),
        }),
    };
}
