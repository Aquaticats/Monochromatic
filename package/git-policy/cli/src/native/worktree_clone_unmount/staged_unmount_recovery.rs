//! What:
//!  The finish of an interrupted unmount from the record's handle:
//!  the four states a killed removal leaves,
//!  the reading of a current record,
//!  the mount the folder's own name lands on,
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
use super::staging_calls::{
    StagingCallRefusal,
    StagingCalls,
};
use super::user_cache_pin::{
    UserCachePin,
    check_live_pin,
};
use crate::diagnostic_log::debug;
use crate::fs_mount_options::MountFacts;
use crate::worktree_clone_mount_protocol::DatasetGuid;
use std::ffi::OsStr;
use std::path::Path;

/// Module tag for diagnostics.
const TAG: &str = "recoverAStagedUnmount";

/// The step a mount that stays after a call names,
/// which is the transition check every unmount in this route makes.
const POST_CALL_CHECK_STEP: &str = "post-call-check";

/// The step a mount that is neither the clone nor the cache's bind names.
const PRE_CALL_CHECK_STEP: &str = "pre-call-check";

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

/// One mount in words,
/// as the handler's log and a refusal say it.
fn mount_words(facts: &MountFacts) -> String {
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
///  so the largest number at a path is not the mount on top:
///  in the state this recovery exists for a clone moved onto the bind carries
///  the number it was given at its slot,
///  and a table read ordered by number answered the bind while the clone stood
///  on it (issue 6673, guest arm 1).
///  The kernel's own resolution is the answer this route's two unmount calls
///  also take,
///  so one read decides the branch and the calls act on the same mount.
///  The descriptor is dropped at once:
///  a descriptor on the clone's mount holds it busy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const top = theMountAtTheName(calls, cache, 'monochromatic-git-policy-cli-staging-808');
/// ```
fn the_mount_at_the_name(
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
///  which refuses when something stands on the folder and says nothing when nothing does.
/// Why:
///  The design finishes a staged unmount only from a current record,
///  and a mount standing on the folder is a staged state whatever the record says,
///  so the next turn's own read of the folder by name would refuse there with the
///  folder's step and never name the reader that answered instead.
///  A refusal here carries the reader's own step word,
///  which is what the receipt a person reads names,
///  and a folder nothing stands on is nothing staged and leaves the turn as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = nothingToFinish(reading, folderPath, sweep);
/// ```
fn nothing_to_finish(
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
                "the staged-folder record of `{}` reads `{}` and nothing stands on the folder, so the recovery finishes nothing and the turn reads the folder by name",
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
/// type RecoveryOutcome = { kind: 'finished'; mountId } | { kind: 'bind-removed' } | { kind: 'not-staged' } | { kind: 'refused'; step; said };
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nothingLeft = proveNothingStands(sweep, name);
/// ```
fn prove_nothing_stands(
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

/// What:
///  The clone's own mount taken down there and then the bind,
///  with the transition proved before the answer.
/// Why:
///  The pair's calls are `unmount_the_staged_mount`'s,
///  and the proof that nothing is left is this file's,
///  so a mount the account stacked in the gap is refused rather than reported as
///  finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finished = unmountTheCloneThere(sweep, record, folder);
/// ```
fn unmount_the_clone_there(
    sweep: &StagedSweep<'_>,
    record: &super::staged_folder_record::StagedFolderRecord,
    folder: &std::fs::File,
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
        TAG,
        format!(
            "the staged unmount took mount {clone_mount} and the bind {bind_mount} down; this is `{}`",
            record.dataset
        )
        .as_str(),
    );
    return match prove_nothing_stands(sweep, record.component.as_str()) {
        Ok(()) => RecoveryOutcome::Finished {
            mount_id: clone_mount,
        },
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
///  so the leftover is taken down and the empty folder is what the turn then
///  binds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removed = unbindTheLeftover(sweep, record, folder, slot);
/// ```
fn unbind_the_leftover(
    sweep: &StagedSweep<'_>,
    record: &super::staged_folder_record::StagedFolderRecord,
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
    let table: Vec<MountFacts> = match sweep.calls.mount_table() {
        Ok(table) => table,
        Err(refusal) => {
            return RecoveryOutcome::Refused {
                step: String::from(refusal.call.word()),
                said: refusal.message("the recovery could not read this process's mount table"),
            };
        }
    };
    let slot_source: Option<String> = table
        .iter()
        .find(|facts| return facts.mount_point == slot)
        .map(|facts| return facts.source.clone());
    debug(
        TAG,
        format!(
            "the bind over `{}` is gone; the slot `{}` reports {}",
            record.component,
            slot.display(),
            match slot_source.as_deref() {
                Some(source) => format!("source `{source}`"),
                None => String::from("no mount"),
            }
        )
        .as_str(),
    );
    return if slot_source.as_deref() == Some(record.dataset.as_str()) {
        RecoveryOutcome::BindRemoved
    } else {
        RecoveryOutcome::Finished {
            mount_id: clone_mount_id,
        }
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
    if let Err(pin) = check_live_pin(sweep.cache, sweep.pin) {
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
