//! What:
//!  Whether a standing removal's clone is proved gone,
//!  the refusal an unforced pending removal gives,
//!  and the lines a control's own pool answer prints.
//! Why:
//!  A pending removal's request rule holds only while the pool does not prove the clone gone,
//!  and a failed or unreadable answer proves nothing either way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const refusal = pendingRemovalRefusal(request, readings, slot, at, binding, mountedAtSlot, setAsideLine);
//! const lines = theRemovalsReading(commonDir, slot, reads);
//! ```

use super::worktree_removal_of_a_bound_clone_types::{
    BoundSlotRemovalAnswer,
    RemovalReads,
    TheRemovalsReadings,
    TheSlotRemoval,
};
use crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::a_bound_slots_removal_sentences::{
    an_unmounted_clones_sentence,
    an_unproved_clones_absence_sentence,
};
use crate::extra_working_folders_for_one_project::reading_the_state_and_link_of_a_worktree_clone::SlotAtTheCommand;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    IntentReading,
    MountOperation,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_readings::BindingReading;
use crate::making_and_mounting_a_worktree_clone::the_state_of_one_zfs_clone_slot::slot_state_classification::SlotRouteState;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_an_existing_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::RemovalEntry;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reading::read_the_removal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::LiveRemovalReads;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_clones_absence::{
    CloneAbsence,
    the_clone_absence,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{
    DatasetReader,
    ZfsDatasetReader,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::{
    BeforeRequests,
    LiveGate,
    Verdict,
    verdict_line,
};
use std::path::Path;

/// What:
///  What one pool answered about whether the clone a standing plan names still stands.
/// Why:
///  A pending removal's request rule holds only while the pool does not prove the clone gone,
///  and a failed or unreadable answer proves nothing either way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProvedCloneAbsence = { kind: 'gone' } | { kind: 'stands' } | { kind: 'unproved'; reason: string };
/// ```
enum ProvedCloneAbsence {
    /// The pool answered and the recorded object is absent.
    Gone,
    /// The pool answered with the recorded clone or another object under its name.
    Stands,
    /// No answer proves the clone gone.
    Unproved(String),
}

/// What:
///  Prove one clone's absence from the pool the command reads.
/// Why:
///  A removal may take the slot only when the pool itself answers that the clone is gone;
///  an absent device,
///  an unanswered read,
///  or an exported pool leaves the refusal standing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const absence = provedCloneAbsence(reads, clone, guid);
/// ```
fn proved_clone_absence(
    reads: &RemovalReads<'_>,
    clone_dataset: &str,
    clone_guid: DatasetGuid,
) -> ProvedCloneAbsence {
    // What: the compatibility gate every account-side pool read asks before its first request.
    // Why:  the absence proof opens the kernel's ZFS device, so a gate that refused must answer here and be named,
    //  rather than the proof opening the device and reporting a pool read failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gate = reads.kind === 'live' ? liveGate : reads.gate;
    // const verdict = gate.verdict();
    // ```
    let gate: &dyn BeforeRequests = match reads {
        RemovalReads::Live => &LiveGate,
        RemovalReads::ScriptedWithProbe {
            gate,
            ..
        } => *gate,
        RemovalReads::Scripted(_pool) => {
            return ProvedCloneAbsence::Unproved(String::from(
                "this control's pool answers no dataset absence read",
            ));
        }
        RemovalReads::Unreadable(reason) => {
            return ProvedCloneAbsence::Unproved(String::from(*reason));
        }
    };
    let verdict: Verdict = gate.verdict();
    if let Verdict::Refused(_refusal) = &verdict {
        return ProvedCloneAbsence::Unproved(format!(
            "the ZFS compatibility gate refused before any pool request, so the clone's absence was not proved: {}",
            verdict_line(&verdict)
        ));
    }
    let live: Option<ZfsDatasetReader> = match reads {
        RemovalReads::Live => match ZfsDatasetReader::open() {
            Ok(reader) => Some(reader),
            Err(error) => return ProvedCloneAbsence::Unproved(error.to_string()),
        },
        _other => None,
    };
    let probe: &dyn DatasetReader = match reads {
        RemovalReads::Live => match &live {
            Some(reader) => reader as &dyn DatasetReader,
            None => {
                return ProvedCloneAbsence::Unproved(String::from("the pool device is not open"));
            }
        },
        RemovalReads::Scripted(_pool) => {
            return ProvedCloneAbsence::Unproved(String::from(
                "this control's pool answers no dataset absence read",
            ));
        }
        RemovalReads::ScriptedWithProbe {
            probe,
            ..
        } => *probe,
        RemovalReads::Unreadable(reason) => {
            return ProvedCloneAbsence::Unproved(String::from(*reason));
        }
    };
    return match the_clone_absence(probe, clone_dataset, clone_guid) {
        Ok(CloneAbsence::Gone) => ProvedCloneAbsence::Gone,
        Ok(CloneAbsence::There {
            ..
        })
        | Ok(CloneAbsence::Reused {
            ..
        }) => ProvedCloneAbsence::Stands,
        Err(stop) => ProvedCloneAbsence::Unproved(stop.message()),
    };
}

/// What:
///  Put the set-aside line before a refusal's message,
///  when entries moved out of the slot folder.
/// Why:
///  The person must learn where their files went before reading why the removal stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = setAsideLine ? `${setAsideLine}${message}\n` : `${message}\n`;
/// ```
pub(super) fn with_set_aside_line(
    set_aside_line: &Option<String>,
    message: String,
) -> String {
    return match set_aside_line {
        Some(line) => format!("{line}{message}\n"),
        None => format!("{message}\n"),
    };
}

/// What:
///  The refusal an unforced removal gives when a pending removal's clone is not proved gone.
/// Why:
///  A removal that resumes its own plan goes on,
///  and one whose standing plan's unmount is not the request
///  (either another operation or another run's nonce),
///  or whose head may be gone,
///  refuses with the sentence of an unmounted clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (force || !pendingRemoval || mountedAtSlot) return undefined;
/// ```
pub(super) fn pending_removal_refusal(
    request: &TheSlotRemoval<'_>,
    readings: &TheRemovalsReadings<'_>,
    slot: &str,
    at: &SlotAtTheCommand,
    binding: &BindingReading,
    mounted_at_slot: bool,
    set_aside_line: &Option<String>,
) -> Option<BoundSlotRemovalAnswer> {
    if request.force.is_given()
        || !matches!(&at.state, SlotRouteState::PendingRemoval { .. })
        || mounted_at_slot
    {
        return None;
    }
    let standing_plan = match binding {
        BindingReading::Record(record) => match record.clone_guid {
            Some(guid) => read_an_existing_plan(request.common_dir, guid)
                .ok()
                .flatten(),
            None => None,
        },
        _other => None,
    };
    let standing_is_an_unmount_request: bool = match (binding, standing_plan.as_ref()) {
        (BindingReading::Record(record), Some(plan)) => match readings
            .sources
            .intents
            .intent_of(record.clone_dataset.as_str())
        {
            Ok(IntentReading::Request(intent)) => {
                intent.operation == MountOperation::Unmount
                    && intent.nonce == plan.facts.unmount_nonce
            }
            _ => false,
        },
        _other => false,
    };
    let plan_names_a_head_that_may_be_gone: bool = match &standing_plan {
        Some(plan) => matches!(
            plan.head,
            HeadWord::Requested | HeadWord::Unknown | HeadWord::Gone
        ),
        None => false,
    };
    if standing_is_an_unmount_request && !plan_names_a_head_that_may_be_gone {
        return None;
    }
    let pending: Option<(&str, DatasetGuid)> = match (&at.state, binding) {
        (
            SlotRouteState::PendingRemoval {
                clone_dataset,
                ..
            },
            BindingReading::Record(record),
        ) => match record.clone_guid {
            Some(guid) => Some((clone_dataset.as_str(), guid)),
            None => None,
        },
        _other => None,
    };
    let absence: ProvedCloneAbsence = match pending {
        Some((clone_dataset, clone_guid)) => {
            proved_clone_absence(&readings.reads, clone_dataset, clone_guid)
        }
        None => ProvedCloneAbsence::Unproved(String::from(
            "the slot's binding record names no clone GUID to prove the clone gone",
        )),
    };
    return match absence {
        ProvedCloneAbsence::Gone => None,
        ProvedCloneAbsence::Stands => {
            if !standing_is_an_unmount_request {
                return Some(BoundSlotRemovalAnswer {
                    stderr: with_set_aside_line(set_aside_line, an_unmounted_clones_sentence(slot)),
                    code: REFUSED_EXIT_CODE,
                });
            }
            None
        }
        ProvedCloneAbsence::Unproved(reason) => Some(BoundSlotRemovalAnswer {
            stderr: with_set_aside_line(
                set_aside_line,
                an_unproved_clones_absence_sentence(slot, reason.as_str()),
            ),
            code: REFUSED_EXIT_CODE,
        }),
    };
}

/// What:
///  The lines a control's own pool answer prints about the removal that was not made:
///  what its proof matched and what it would lose,
///  or the check that stopped it,
///  or the pool that could not be read.
/// Why:
///  Every arm ends with the same promise,
///  that nothing was written and nothing was deleted,
///  and each names the step a person's next command belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = theRemovalsReading(commonDir, slot, reads);
/// ```
pub(super) fn the_removals_reading(
    common_dir: &Path,
    slot: &str,
    reads: &RemovalReads<'_>,
) -> String {
    let entry: RemovalEntry<'_> = RemovalEntry {
        common_dir,
        slot,
    };
    let reading: Result<_, String> = match reads {
        RemovalReads::Scripted(pool)
        | RemovalReads::ScriptedWithProbe {
            pool,
            ..
        } => match read_the_removal(&entry, *pool) {
            Ok(reading) => Ok(reading),
            Err(stop) => Err(stop.message()),
        },
        RemovalReads::Unreadable(reason) => return unreadable_pool(reason),
        RemovalReads::Live => match LiveRemovalReads::open() {
            Ok(live) => match read_the_removal(&entry, &live) {
                Ok(reading) => Ok(reading),
                Err(stop) => Err(stop.message()),
            },
            Err(reason) => return unreadable_pool(reason.as_str()),
        },
    };
    return match reading {
        Ok(proved) => {
            let mut lines: Vec<String> = proved.lines();
            lines.push(String::new());
            format!("{}\n", lines.join("\n"))
        }
        Err(sentence) => format!(
            "the removal's own checks stopped it before anything was written:\n{sentence}\n"
        ),
    };
}

/// The lines one refusal prints when the pool raised no proof at all.
fn unreadable_pool(reason: &str) -> String {
    return format!(
        "the removal's lineage proof could not run, because {reason}\nNothing was unmounted and nothing was written, so every snapshot, bookmark, record and registration still stands.\n"
    );
}
