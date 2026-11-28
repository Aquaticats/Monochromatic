//! What:
//!  The finish of an interrupted unmount from the record's handle:
//!  the four states a killed removal leaves,
//!  the reading of a current record,
//!  and the call each state takes.
//! Why:
//!  The decision lets a later sweep finish an interrupted unmount from the
//!  record:
//!  a clone staged on the bind is unmounted there,
//!  and a bind left over an empty folder is unbound
//!  (`doc/decision/cli-git-zfs-staging-under-cache.md`,
//!  "How a later sweep finishes an unmount").
//!  The recovery sits apart from the sweep that files a receipt,
//!  because the wrapper's arm reads its answer and nothing else does.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = recoverAStagedUnmount(sweep, slot, cloneMountId);
//! ```

use super::staged_record_reading::{
    RecordReading,
    read_staged_record,
};
use super::staged_unmount_held::{
    HeldOutcome,
    HeldUnmount,
    unmount_the_staged_mount,
};
use super::staging_calls::StagingCalls;
use super::user_cache_pin::{
    UserCachePin,
    check_live_pin,
};
use crate::diagnostic_log::debug;
use crate::worktree_clone_mount_protocol::DatasetGuid;
use std::path::Path;

/// Module tag for diagnostics.
const TAG: &str = "recoverAStagedUnmount";

/// What:
///  The words a reading answers with,
///  so one line of the handler's log names which reader refused.
/// Why:
///  The recovery's own answer to the removal names a step and nothing else,
///  and a person reading the log needs the reader the record stopped at.
fn reading_words(reading: &RecordReading) -> String {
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
///  One later sweep's reading of a record.
/// Why:
///  The sweep opens the folder from the handle and makes the held-descriptor
///  calls,
///  so a fresh process finishes what a killed handler left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sweep = { cache; cachePath; guid; boot; pin; calls };
/// ```
pub struct StagedSweep<'a> {
    /// The account's cache descriptor.
    pub cache: &'a std::fs::File,
    /// The account's cache folder.
    pub cache_path: &'a Path,
    /// The clone's GUID.
    pub guid: DatasetGuid,
    /// This boot's identifier.
    pub boot: &'a str,
    /// The `user-cache` pin.
    pub pin: &'a UserCachePin,
    /// The mount calls.
    pub calls: &'a dyn StagingCalls,
}

/// What:
///  What a later run found when it looked for an interrupted unmount.
/// Why:
///  The four kill points leave four distinct states,
///  and the next run must finish each from the record rather than refuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecoveryOutcome = { kind: 'finished'; mountId } | { kind: 'bind-removed' } | { kind: 'not-staged'; why } | { kind: 'refused'; step; said };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RecoveryOutcome {
    /// The clone is gone and the bind is gone;
    /// a `done` receipt is owed.
    Finished {
        /// The clone's mount number when it was still there,
        /// or zero when the run only found the bind.
        mount_id: u64,
    },
    /// The bind covered an empty folder while the clone stood at its slot;
    /// the bind is now gone and the ordinary turn may bind again.
    BindRemoved,
    /// No current record describes a staged state.
    NotStaged,
    /// The state could not be finished,
    /// and the step says why.
    Refused {
        /// The step that refused.
        step: String,
        /// What refused.
        said: String,
    },
}

/// One topmost row at the folder path.
fn topmost_row(
    table: &[crate::fs_mount_options::MountFacts],
    path: &Path,
) -> Option<crate::fs_mount_options::MountFacts> {
    return table
        .iter()
        .filter(|facts| return facts.mount_point == path)
        .max_by_key(|facts| return facts.mount_id)
        .cloned();
}

/// What:
///  The answer a record this boot cannot act on leaves,
///  which refuses when something stands on the folder and says nothing when nothing does.
/// Why:
///  The design finishes a staged unmount only from a current record,
///  and a mount standing on the folder is a staged state whatever the record says,
///  so the next turn's own read of the folder by name would refuse there with the
///  folder's step and never name the reader that answered instead.
///  A refusal here carries the reader's own step word,
///  which is what the receipt a person reads names,
///  and a folder no row names is nothing staged and leaves the turn as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = nothingToFinish(reading, folderPath, calls);
/// ```
fn nothing_to_finish(
    reading: &RecordReading,
    folder_path: &Path,
    calls: &dyn StagingCalls,
) -> RecoveryOutcome {
    let table = match calls.mount_table() {
        Ok(table) => table,
        Err(refusal) => {
            return RecoveryOutcome::Refused {
                step: String::from(refusal.call.word()),
                said: refusal.message(
                    "the staged-folder recovery could not read this process's mount table",
                ),
            };
        }
    };
    let Some(top) = topmost_row(table.as_slice(), folder_path) else {
        debug(
            TAG,
            format!(
                "the staged-folder record of `{}` reads `{}` and no row of this process's mount table names the folder, so the recovery finishes nothing and the turn reads the folder by name",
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
            "the staged-folder record of `{}` reads `{}` and mount {} with source `{}` stands on that folder. The recovery finishes a staged unmount only from a current record, so nothing was unmounted and anything holding that mount is still there",
            folder_path.display(),
            reading_words(reading),
            top.mount_id,
            top.source
        ),
    };
}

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
///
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
        super::staged_folder_record::StagedFolderRecord,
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
            return nothing_to_finish(&reading, folder_path.as_path(), sweep.calls);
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
    if let Err(pin) = check_live_pin(sweep.cache, sweep.pin) {
        return RecoveryOutcome::Refused {
            step: String::from("user-cache-pin"),
            said: pin.message(),
        };
    }
    let table = match sweep.calls.mount_table() {
        Ok(table) => table,
        Err(refusal) => {
            return RecoveryOutcome::Refused {
                step: String::from(refusal.call.word()),
                said: refusal.message("the recovery could not read the mount table"),
            };
        }
    };
    let cache_facts = match sweep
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
    let Some(top) = topmost_row(table.as_slice(), folder_path.as_path()) else {
        debug(
            TAG,
            format!(
                "no row of this process's mount table names `{}`, so nothing stands on the staging folder",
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
            "the topmost mount at `{}` is {} with source `{}` and root `{}`",
            folder_path.display(),
            top.mount_id,
            top.source,
            top.root.display()
        )
        .as_str(),
    );
    if top.source == record.dataset && top.root == Path::new("/") {
        return match unmount_the_staged_mount(&HeldUnmount {
            cache: sweep.cache,
            folder: &folder,
            name: record.component.as_str(),
            clone_source: record.dataset.as_str(),
            calls: sweep.calls,
        }) {
            HeldOutcome::Unmounted {
                ..
            } => RecoveryOutcome::Finished {
                mount_id: top.mount_id,
            },
            HeldOutcome::Retained {
                step,
                said,
                ..
            } => RecoveryOutcome::Refused {
                step,
                said,
            },
        };
    }
    if top.source == cache_facts.source && top.root != Path::new("/") {
        let slot_source = table
            .iter()
            .find(|facts| return facts.mount_point == slot)
            .map(|facts| return facts.source.clone());
        let clone_at_slot: bool = slot_source.as_deref() == Some(record.dataset.as_str());
        if let Err(refusal) = sweep.calls.unmount_top(&folder) {
            return RecoveryOutcome::Refused {
                step: String::from(refusal.call.word()),
                said: refusal.message("the leftover bind could not be unbound"),
            };
        }
        return if clone_at_slot {
            RecoveryOutcome::BindRemoved
        } else {
            RecoveryOutcome::Finished {
                mount_id: clone_mount_id,
            }
        };
    }
    return RecoveryOutcome::Refused {
        step: String::from("pre-call-check"),
        said: format!(
            "the topmost mount at the staging folder is {} with source `{}`, which is neither the clone `{}` nor the cache bind `{}`",
            top.mount_id, top.source, record.dataset, cache_facts.source
        ),
    };
}
