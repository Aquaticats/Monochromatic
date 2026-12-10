//! What:
//!  The staged-folder recovery's turn:
//!  the record's reading,
//!  the `user-cache` pin,
//!  the mount the folder's own name lands on,
//!  and the one call each reading takes.
//! Why:
//!  The decision lets a later sweep finish an interrupted unmount from the
//!  record:
//!  a clone staged on the bind is unmounted there,
//!  and a bind left over an empty folder is unbound
//!  (`doc/decision/cli-git-zfs-staging-under-cache.md`,
//!  "How a later sweep finishes an unmount").
//!  The recovery sits apart from the sweep that files a receipt,
//!  because the wrapper's arm reads its answer and nothing else does.
//!  The three files below this one hold the values,
//!  the reads and the calls,
//!  so this turn reads as the order it runs
//!  (`AGENTS.md`,
//! rules `MXL` and `LYF`).
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = recoverAStagedUnmount(sweep, slot, cloneMountId);
//! ```

use super::staged_record_reading::{
    RecordReading,
    read_staged_record,
};
use super::staged_unmount_recovery_calls::{
    unbind_the_leftover,
    unmount_the_clone_there,
};
use super::staged_unmount_recovery_outcome::{
    RecoveryOutcome,
    StagedSweep,
};
use super::staged_unmount_recovery_reads::{
    mount_words,
    nothing_to_finish,
    reading_words,
    the_mount_at_the_name,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts;
use std::path::Path;

/// Module tag for diagnostics,
/// which names this turn's own logged answers.
const TAG: &str = "recoverAStagedUnmount";

/// The step a mount that is neither the clone nor the cache's bind names.
const PRE_CALL_CHECK_STEP: &str = "pre-call-check";

/// What:
///  Finish an interrupted unmount before the normal turn runs.
/// Why:
///  The accepted staging design lets a later `unmount` intent's sweep complete
///  an interrupted removal from the record's handle:
///  a clone staged on the bind is unmounted there,
///  a bind left over an empty folder is unbound,
///  and a state with neither left files the receipt the waiting command reads.
///  The slot is the one path the record does not carry,
///  so the caller passes it.
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = recoverAStagedUnmount(sweep, slot);
/// ```
pub fn recover_a_staged_unmount(
    sweep: &StagedSweep<'_>,
    slot: &Path,
    clone_mount_id: u64,
) -> RecoveryOutcome {
    let folder_path = sweep
        .cache_path
        .join(super::staging_folder_name::staging_folder_name(sweep.guid));
    let reading: RecordReading = read_staged_record(
        sweep.cache,
        sweep.guid,
        sweep.boot,
        folder_path.as_path(),
        sweep.calls,
    );
    debug(
        TAG,
        format!(
            "the staged-folder record for `{}` reads `{}`",
            folder_path.display(),
            reading_words(&reading)
        )
        .as_str(),
    );
    let (record, folder): (
        crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::StagedFolderRecord,
        std::fs::File,
    ) = match reading {
        RecordReading::Current {
            record,
            folder,
        } => (record, folder),
        RecordReading::Void {
            ..
        }
        | RecordReading::Unrecorded {
            ..
        }
        | RecordReading::Absent => {
            let name: String = super::staging_folder_name::staging_folder_name(sweep.guid);
            return nothing_to_finish(&reading, folder_path.as_path(), sweep, name.as_str());
        }
        RecordReading::Refused {
            step,
            said,
        } => {
            return RecoveryOutcome::Refused {
                step,
                said,
            };
        }
    };
    if let Err(pin) = super::user_cache_pin::check_live_pin(sweep.cache, sweep.pin) {
        return RecoveryOutcome::Refused {
            step: String::from("user-cache-pin"),
            said: pin.message(),
        };
    }
    let cache_facts: MountFacts = match sweep
        .calls
        .mount_facts(sweep.calls.mount_id(sweep.cache).unwrap_or(0))
    {
        Ok(facts) => facts,
        Err(refusal) => {
            return RecoveryOutcome::Refused {
                step: String::from(refusal.call.word()),
                said: refusal.message("the recovery could not read the cache's row"),
            };
        }
    };
    let top: Option<MountFacts> =
        match the_mount_at_the_name(sweep.calls, sweep.cache, record.component.as_str()) {
            Ok(top) => top,
            Err(refusal) => {
                return RecoveryOutcome::Refused {
                    step: String::from(refusal.call.word()),
                    said: refusal.message(
                        "the recovery could not read the mount the folder's name lands on",
                    ),
                };
            }
        };
    let Some(standing) = top else {
        debug(
            TAG,
            format!(
                "nothing stands on `{}`, so the clone and its bind are already gone",
                folder_path.display()
            )
            .as_str(),
        );
        return RecoveryOutcome::Finished {
            mount_id: clone_mount_id,
        };
    };
    debug(
        TAG,
        format!(
            "the folder's name `{}` lands on {}",
            folder_path.display(),
            mount_words(&standing)
        )
        .as_str(),
    );
    if standing.source == record.dataset && standing.root == Path::new("/") {
        return unmount_the_clone_there(sweep, &record, &folder);
    }
    if standing.source == cache_facts.source && standing.root != Path::new("/") {
        return unbind_the_leftover(sweep, &record, &folder, slot, clone_mount_id);
    }
    return RecoveryOutcome::Refused {
        step: String::from(PRE_CALL_CHECK_STEP),
        said: format!(
            "the folder's name `{}` lands on {}, which is neither the clone `{}` nor the cache bind `{}`, so nothing was unmounted",
            folder_path.display(),
            mount_words(&standing),
            record.dataset,
            cache_facts.source
        ),
    };
}
