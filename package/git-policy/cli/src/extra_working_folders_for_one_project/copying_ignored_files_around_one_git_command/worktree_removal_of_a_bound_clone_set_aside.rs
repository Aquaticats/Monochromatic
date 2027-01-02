//! What:
//!  Drops a binding whose clone was set aside for the commit service,
//!  and moves the entries of a bare slot folder aside before mounting its clone.
//! Why:
//!  A set-aside clone is no longer the slot's,
//!  and the root handler mounts nothing over a folder that holds entries,
//!  so both checks must finish before a removal touches the slot.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! binding = settleASetAsideClonesBinding(request, home, slot, binding);
//! const step = setAsideUnmountedSlotsEntries(request, readings, slot, at);
//! ```

use super::worktree_removal_of_a_bound_clone_types::{
    BoundSlotRemovalAnswer,
    TheRemovalsReadings,
    TheSlotRemoval,
};
use crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::a_bound_slots_removal_sentences::a_set_aside_clones_unforced_removal_sentence;
use crate::extra_working_folders_for_one_project::reading_the_state_and_link_of_a_worktree_clone::{
    SlotAtTheCommand,
    the_slot_at_with,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::is_a_given_up_clone;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::binding_name;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_readings::BindingReading;
use crate::making_and_mounting_a_worktree_clone::the_state_of_one_zfs_clone_slot::slot_state_classification::SlotRouteState;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_entries_below_an_unmounted_clone::{
    SetAsideOutcome,
    SetAsideRefusal,
    mount_a_clone_at_its_slot,
    set_aside_entries_below_unmounted_clone,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_entries_below_an_unmounted_clone_kept_folder::entries_except_the_pointer;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_mounts::{
    CloneMount,
    clone_mount_of,
    read_mount_rows,
    slot_mount_of,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::read_the_recorded_binding;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_slot_claim::take_the_removals_claim;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What the set-aside check did to the request's slot readings.
/// Why:
///  A slot with nothing to move keeps its old reading,
///  a moved folder leaves a new reading and the line naming the folder,
///  and a refusal answers the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetAsideStep = 'unchanged' | { kind: 'changed'; at; unmountedClone; line } | { kind: 'refused'; answer };
/// ```
pub(super) enum SetAsideStep {
    /// The slot needed no set-aside check,
    /// or held nothing to move.
    Unchanged,
    /// The entries moved aside and the slot was read again.
    Changed {
        /// The slot's reading after the mount request answered.
        at: Box<SlotAtTheCommand>,
        /// Whether the slot still reads as an unmounted clone.
        unmounted_clone: bool,
        /// The line naming the folder the entries moved to,
        /// with its final newline.
        set_aside_line: String,
    },
    /// The command refuses with this answer.
    Refused(BoundSlotRemovalAnswer),
}

/// What:
///  Drop the add's binding record whose clone already stands in the set-aside folder.
/// Why:
///  The slot's half checkout is Git's to remove once the add no longer owns a clone there,
///  and the set-aside copy's records stay where the commit service reads them.
///
/// # Errors
/// The record file stands and cannot be removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dropASetAsideClonesBinding(home: string, slot: string, record: BindingRecord): void
/// ```
fn drop_a_set_aside_clones_binding(
    home: &Path,
    slot: &str,
    record: &BindingRecord,
) -> Result<(), String> {
    let path: PathBuf = home.join(binding_name(slot));
    // What: `remove_file` deletes one file, and `NotFound` means the record is already gone.
    // Why:  a record that no longer stands needs no second removal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { await rm(path); } catch (error) { if (error.code !== 'ENOENT') throw error; }
    // ```
    return match std::fs::remove_file(path.as_path()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!(
            "the wrapper's record {} names the worktree copy `{}` that was set aside for the commit service, and the record could not be removed ({error}), so the removal did not run. Ways forward: fix what the error names and run `git worktree remove` again",
            path.display(),
            record.clone_dataset
        )),
    };
}

/// What:
///  Drop the binding record of a clone already set aside,
///  when the removal carries a force.
/// Why:
///  That clone is no longer this slot's,
///  so without force the removal refuses and changes nothing,
///  while with force the binding is dropped and the ordinary removal takes the slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (binding.kind === 'record' && isAGivenUpClone(commonDir, binding.record.cloneDataset)) {
///   if (!force) throw refused(aSetAsideClonesUnforcedRemovalSentence(slot));
///   dropBinding(home, slot); binding = { kind: 'absent' };
/// }
/// return binding;
/// ```
pub(super) fn settle_a_set_aside_clones_binding(
    request: &TheSlotRemoval<'_>,
    home: &Path,
    slot: &str,
    binding: BindingReading,
) -> Result<BindingReading, BoundSlotRemovalAnswer> {
    let records_a_set_aside_clone: bool = match &binding {
        BindingReading::Record(record) => {
            is_a_given_up_clone(request.common_dir, record.clone_dataset.as_str())
        }
        _other => false,
    };
    if !records_a_set_aside_clone {
        return Ok(binding);
    }
    if !request.force.is_given() {
        return Err(BoundSlotRemovalAnswer {
            stderr: format!("{}\n", a_set_aside_clones_unforced_removal_sentence(slot)),
            code: REFUSED_EXIT_CODE,
        });
    }
    if let BindingReading::Record(record) = &binding
        && let Err(said) = drop_a_set_aside_clones_binding(home, slot, record)
    {
        return Err(BoundSlotRemovalAnswer {
            stderr: format!("{said}\n"),
            code: REFUSED_EXIT_CODE,
        });
    }
    return Ok(BindingReading::Absent);
}

/// What:
///  Move every entry of a bare slot folder below an unmounted clone aside,
///  ask for the mount when anything moved,
///  and read the slot again.
/// Why:
///  The root handler refuses to mount over a folder with entries other than the pointer,
///  so the account moves them aside first and then asks for the mount itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = setAsideUnmountedSlotsEntries(request, readings, slot, at);
/// ```
pub(super) fn set_aside_unmounted_slots_entries(
    request: &TheSlotRemoval<'_>,
    readings: &TheRemovalsReadings<'_>,
    slot: &str,
    at: &SlotAtTheCommand,
) -> SetAsideStep {
    let clone_being_removed: Option<&str> = match &at.state {
        SlotRouteState::MountedManagedClone {
            clone_dataset,
        }
        | SlotRouteState::PendingRemoval {
            clone_dataset,
            ..
        } => Some(clone_dataset.as_str()),
        _other => None,
    };
    let mounted_at_slot: bool = match clone_being_removed {
        Some(clone_dataset) => matches!(
            clone_mount_of(
                &read_mount_rows(readings.sources.mounts),
                &slot_mount_of(readings.sources.mounts, request.target),
                clone_dataset,
                request.target,
            ),
            CloneMount::AtItsSlot
        ),
        None => false,
    };
    // What: whether the slot folder is a bare underlay a person may have written into, with no clone mounted over it.
    // Why:  a pending removal or a known unmounted clone must move those entries aside before anything is destroyed,
    //  or the settle would refuse a folder a person filled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bareUnmounted = target.isDirectory() && !mountedAtSlot && (state.kind === 'known-unmounted-clone' || state.kind === 'pending-removal');
    // ```
    let bare_unmounted_clone: bool = request.target.is_dir()
        && !mounted_at_slot
        && matches!(
            &at.state,
            SlotRouteState::KnownUnmountedClone { .. } | SlotRouteState::PendingRemoval { .. }
        );
    if !bare_unmounted_clone {
        return SetAsideStep::Unchanged;
    }
    let known_unmounted: bool = matches!(&at.state, SlotRouteState::KnownUnmountedClone { .. });
    let recorded = match read_the_recorded_binding(request.common_dir, slot) {
        Ok(recorded) => recorded,
        Err(stop) => {
            return SetAsideStep::Refused(BoundSlotRemovalAnswer {
                stderr: format!("{}\n", stop.message()),
                code: REFUSED_EXIT_CODE,
            });
        }
    };
    // What: the entries in the bare slot folder other than its `.git` pointer.
    // Why:  a folder with nothing to move needs no claim written and stays untouched, so a refusal or a scripted
    //  answer changes no byte of the slot's records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = entriesExceptThePointer(recorded.slotPath);
    // if (entries.length === 0) continue;
    // ```
    let entries: Vec<std::ffi::OsString> = match entries_except_the_pointer(
        recorded.slot_path.as_path(),
    ) {
        Ok(names) => names,
        Err(said) => {
            return SetAsideStep::Refused(BoundSlotRemovalAnswer {
                stderr: format!(
                    "Nothing was moved in the worktree folder below the unmounted worktree `{slot}`: {said} Nothing was removed. Ways forward: fix what refused the read or rename, then run `git worktree remove -- {slot}` or `git monochromatic-git-policy-cli cancel-worktree-removal -- {slot}` again.\n"
                ),
                code: REFUSED_EXIT_CODE,
            });
        }
    };
    if entries.is_empty() {
        return SetAsideStep::Unchanged;
    }
    let checkout: &Path = request.common_dir.parent().unwrap_or(request.common_dir);
    let _recovery_claim = match take_the_removals_claim(request.common_dir, slot) {
        Ok(claim) => claim,
        Err(stop) => {
            return SetAsideStep::Refused(BoundSlotRemovalAnswer {
                stderr: format!(
                    "The worktree folder below the unmounted worktree `{slot}` was not touched, because this removal could not lock it: {}\n",
                    stop.message()
                ),
                code: REFUSED_EXIT_CODE,
            });
        }
    };
    match set_aside_entries_below_unmounted_clone(
        checkout,
        request.common_dir,
        slot,
        recorded.slot_path.as_path(),
    ) {
        Ok(SetAsideOutcome::NothingToMove) => return SetAsideStep::Unchanged,
        Ok(SetAsideOutcome::Moved {
            folder,
        }) => {
            let set_aside_line: String = format!(
                "The entries that lay in the worktree folder below the unmounted worktree `{slot}` were moved to {}, where every one of them is kept until you remove that folder.\n",
                folder.display()
            );
            if !known_unmounted {
                return SetAsideStep::Changed {
                    at: Box::new(at.clone()),
                    unmounted_clone: false,
                    set_aside_line,
                };
            }
            if let Err(said) = mount_a_clone_at_its_slot(
                request.common_dir,
                recorded.clone_dataset.as_str(),
                recorded.clone_guid,
                recorded.slot_path.as_path(),
            ) {
                return SetAsideStep::Refused(BoundSlotRemovalAnswer {
                    stderr: format!(
                        "The entries that lay in the worktree folder below the unmounted worktree `{slot}` were moved to {}, where every one of them is kept until you remove that folder. The worktree could not be mounted: {said} Nothing was removed. Ways forward: run `git monochromatic-git-policy-cli cancel-worktree-removal -- {slot}` to try the mount again, then inspect your files under that folder before trying removal again.\n",
                        folder.display()
                    ),
                    code: REFUSED_EXIT_CODE,
                });
            }
            let at_after: SlotAtTheCommand = the_slot_at_with(
                request.common_dir,
                slot,
                request.target,
                readings.sources.mounts,
                readings.sources.intents,
            );
            let unmounted_clone: bool =
                matches!(&at_after.state, SlotRouteState::KnownUnmountedClone { .. });
            if !matches!(&at_after.state, SlotRouteState::MountedManagedClone { .. }) {
                return SetAsideStep::Refused(BoundSlotRemovalAnswer {
                    stderr: format!(
                        "{}The worktree `{slot}` still is not mounted at its folder after the mount request answered, so nothing was removed. Ways forward: run `git monochromatic-git-policy-cli cancel-worktree-removal -- {slot}` from the main checkout, and inspect your files under the folder named above.\n",
                        set_aside_line.as_str()
                    ),
                    code: REFUSED_EXIT_CODE,
                });
            }
            return SetAsideStep::Changed {
                at: Box::new(at_after),
                unmounted_clone,
                set_aside_line,
            };
        }
        Err(refusal) => {
            let said: String = match refusal {
                SetAsideRefusal::InUse {
                    why,
                } => format!(
                    "Nothing was moved in the worktree folder below the unmounted worktree `{slot}`, because a process still works there: {why} Nothing was removed. Ways forward: end those processes, then run `git worktree remove -- {slot}` or `git monochromatic-git-policy-cli cancel-worktree-removal -- {slot}` again."
                ),
                SetAsideRefusal::Refused {
                    said,
                } => format!(
                    "Nothing was moved in the worktree folder below the unmounted worktree `{slot}`: {said} Nothing was removed. Ways forward: fix what refused the read or rename, then run `git worktree remove -- {slot}` or `git monochromatic-git-policy-cli cancel-worktree-removal -- {slot}` again."
                ),
            };
            return SetAsideStep::Refused(BoundSlotRemovalAnswer {
                stderr: format!("{said}\n"),
                code: REFUSED_EXIT_CODE,
            });
        }
    }
}
