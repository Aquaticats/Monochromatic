//! What:
//!  What one `git worktree remove` of a slot a whole managed clone is bound to does,
//!  mounted or not:
//!  the whole removal,
//!  with the slot's state printed beside its report,
//!  or the refusal that proves nothing and changes nothing.
//! Why:
//!  Git's own removal deletes the registration and the slot's underlay folder,
//!  which is the pointer the add kept for `git worktree prune`,
//!  and the clone dataset with the person's checked-out files would then be reachable by nobody
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Unmounted,
//! pruned or moved worktrees";
//!  plan step 12).
//!  Only the states that prove a whole worktree take that path:
//!  a clone mounted at its slot,
//!  one unmounted from it,
//!  a slot a destruction plan names,
//!  and,
//!  with a force,
//!  a destruction plan that cannot be read and a clone an earlier removal's unmount left on its staging folder.
//!  An unfinished add can already own a clone.
//!  Its registration then stays with that clone.
//!  An add before clone creation keeps its ordinary cleanup,
//!  and a slot nothing proves stays Git's unless the reading is the mount no record names,
//!  the record of another path,
//!  or a mount table nobody could read,
//!  which refuse as the owner answered on 2026-11-26.
//!  A record filed under the slot's name that cannot be read refuses too,
//!  as the move already refuses,
//!  because nothing then proves the removal would not delete a managed clone's slot.
//!  Every spelling of `git worktree remove` that names such a slot takes this path,
//!  whatever options stand before the operand:
//!  `SPEC.md` exempts none,
//!  and Git's own lock hint steers a person to the double force,
//!  which would otherwise delete the registration and the underlay pointer
//!  while the clone stands
//!  (`worktree_remove_plan::parse_removal_target`).
//!  The whole removal is the wrapper's own,
//!  and this file only decides that the slot holds a whole clone and prints what it proved about it:
//!  the order,
//!  the batch,
//!  the head destroy,
//!  the origin cleanup,
//!  the settle and the records are
//!  `removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_command_path`
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 16).
//!  The owner answered on 2026-11-28 that two forces pass every refusal this
//!  removal has and that one force passes the two states the removal can answer
//!  for itself,
//!  so this file passes the count to the order and refuses Git's own cleanliness reading without a force:
//!  "Two force does everything.
//! One force - you pick."
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "What force does on a ZFS removal,
//! two refusals without it,
//! and the foundation pick").
//!  A clone unmounted from its slot has no worktree to read,
//!  and the owner's pick of the same day refuses an unforced removal there while
//!  a removal that resumes its own plan goes on,
//!  because its first run read the clone while it was mounted
//!  (that record's "An unforced removal of an unmounted clone refuses,
//! where no run of the removal read it while it was mounted").
//!  The clone's mount intent is read through the caller's reader,
//!  as the pool is,
//!  so a host control answers it without opening this machine's ZFS device.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ending = theRemovalOfABoundClone({ target, commonDir, force, reads, cleanliness, sources }); // undefined leaves the removal to Git
//! ```

use crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE;
// A pending add first records the clone identity at the cloned phase.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_mounts::{
    CloneMount,
    clone_mount_of,
    read_mount_rows,
    slot_mount_of,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_an_existing_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_clones_absence::{
    CloneAbsence,
    the_clone_absence,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{
    DatasetReader,
    ZfsDatasetReader,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    IntentReading,
    MountOperation,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::{
    BeforeRequests,
    LiveGate,
    Verdict,
    verdict_line,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::is_a_given_up_clone;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    home_folder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_command_path::{
    TheRemovalAnswer,
    complete_the_bound_clones_removal,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_entries_below_an_unmounted_clone::{
    SetAsideOutcome,
    SetAsideRefusal,
    entries_except_the_pointer,
    mount_a_clone_at_its_slot,
    set_aside_entries_below_unmounted_clone,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::RemovalEntry;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::read_the_recorded_binding;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_slot_claim::take_the_removals_claim;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reading::read_the_removal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::{
    LiveRemovalReads,
    RemovalPoolReads,
};
use crate::making_and_mounting_a_worktree_clone::the_state_of_one_zfs_clone_slot::slot_state_classification::{
    ProofStoppedBy,
    SlotRouteState,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::reading_the_live_state_of_one_clone_slot::slot_state_live_read::{
    GatedCloneIntentReads,
    SlotReadingSources,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_readings::{
    BindingReading,
    read_binding_reading,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::a_bound_slots_removal_sentences::{
    a_set_aside_clones_unforced_removal_sentence,
    an_unmounted_clones_sentence,
    an_unproved_clones_absence_sentence,
    unproved_slot_sentence,
    unreadable_record_sentence,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::a_worktrees_cleanliness_sentence::a_worktrees_cleanliness_sentence;
use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::TheSlotsCleanliness;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_said_before_it_runs::{
    TheOpeningLinesArm,
    TheRemovalSaidBeforeItRuns,
    TheRemovalsOpeningLine,
    say_then_run_the_removal,
    the_opening_line,
};
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::LiveMountedDatasets;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  How one command's refusal reads the pool.
/// Why:
///  The release answer opens the kernel's ZFS device,
///  and a control answers the same three reads without one,
///  so the reading a person meets and the reading a control proves are the same call over one seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reads = { kind: 'live' } | { kind: 'scripted'; pool } | { kind: 'unreadable'; reason };
/// ```
pub enum RemovalReads<'a> {
    /// The release answer:
    /// the device behind the start-time compatibility gate.
    Live,
    /// A pool a control scripts.
    Scripted(&'a dyn RemovalPoolReads),
    /// A pool a control scripts whose dataset reader answers separately.
    ScriptedWithProbe {
        /// The pool's identity and listing answers.
        pool: &'a dyn RemovalPoolReads,
        /// The reader that proves one clone's absence.
        probe: &'a dyn DatasetReader,
        /// The compatibility gate the absence proof asks before it reads the pool.
        gate: &'a dyn BeforeRequests,
    },
    /// A pool that cannot be read,
    /// with the reason its reader answered.
    Unreadable(&'a str),
}

/// What:
///  What one `git worktree remove` of a bound slot names,
///  and the two readings the forwarded path makes over this machine.
/// Why:
///  The command names the worktree and its repository,
///  the force count decides which refusals it passes,
///  and the cleanliness is Git's own reading of the files a destroy would take.
///  A control hands in a cleanliness of its own,
///  so no control reads a person's files.
///
///  The arm arrives here because the crate root builds it and threads it down
///  every frame a forwarded run passes through,
///  and only a removal carrying two forces ever asks it anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheSlotRemoval = { target, commonDir, force, cleanliness, forcedArm };
/// ```
pub struct TheSlotRemoval<'a> {
    /// The worktree the command names,
    /// in every spelling Git accepts.
    pub target: &'a Path,
    /// The common Git directory of the command's repository.
    pub common_dir: &'a Path,
    /// How many forces the command carried,
    /// counted the way Git counts them.
    pub force: RemovalForce,
    /// Git's own reading of the files at the slot,
    /// which a removal without force refuses to take.
    pub cleanliness: &'a dyn TheSlotsCleanliness,
    /// The arm a removal carrying two forces hands its holders to.
    pub forced_arm:
        &'a dyn crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds,
    /// The cleanup of the comparison clone an interrupted proof left behind,
    /// called under the slot's claim before the removal unmounts or destroys anything.
    pub(crate) compare_clone_cleanup: &'a dyn Fn(&Path, &str) -> Result<(), String>,
}

/// What:
///  The pool and the slot readings one decision of a bound slot is made over:
///  the release's live readings,
///  or the ones a host control answers.
/// Why:
///  A control may open neither this machine's ZFS device nor read its mounts,
///  and the release reads both,
///  so the two arrive together as one value and no caller can pair a scripted
///  pool with the live mount table by mistake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheRemovalsReadings = { reads, sources };
/// ```
pub struct TheRemovalsReadings<'a> {
    /// The pool reads this command may make.
    pub reads: RemovalReads<'a>,
    /// The mount table and the clone's intent.
    pub sources: &'a SlotReadingSources<'a>,
}

/// What:
///  What one removal of a bound clone answers instead of running Git:
///  the lines the person reads and the status the command ends in.
/// Why:
///  A finished removal is no failure and no refusal,
///  and the forwarded command path has one shape for "this step answered and Git does not run",
///  so the status travels with the lines
///  (`what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward`,
///  `ForwardedRun::Failed`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BoundSlotRemovalAnswer = { stderr: string; code: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundSlotRemovalAnswer {
    /// The lines the person reads.
    pub stderr: String,
    /// The status the command ends in,
    /// which is `0` for a removal that finished and `1` for one that did not.
    pub code: i32,
}

/// What:
///  What one `git worktree remove` of a slot a whole managed clone is bound to does,
///  over the pool and the slot sources the release reads.
/// Why:
///  A command that answers instead of running Git carries its own lines and status,
///  and Git never runs against the slot.
///  This is the release's own wiring of the readings,
///  and a control calls `the_removal_with` with its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = theRemovalOfABoundClone({ target, commonDir, force, reads: { kind: 'live' }, cleanliness: liveCleanliness, sources });
/// ```
pub fn the_removal_of_a_bound_clone(
    request: &TheSlotRemoval<'_>
) -> Option<BoundSlotRemovalAnswer> {
    let mounts: LiveMountedDatasets = LiveMountedDatasets;
    let gate: LiveGate = LiveGate;
    let intents: GatedCloneIntentReads<'_> = GatedCloneIntentReads::new(&gate);
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    return the_removal_with(
        request,
        &TheRemovalsReadings {
            reads: RemovalReads::Live,
            sources: &sources,
        },
    );
}

/// What:
///  Complete this bound clone's removal with the slot and options this command read.
/// Why:
///  `TheRemovalSaidBeforeItRuns` takes a named type or a plain closure,
///  not a capturing closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CompleteTheBoundClonesRemoval { run() { return completeTheBoundClonesRemoval(this.request, this.slot); } }
/// ```
struct CompleteTheBoundClonesRemoval<'request, 'slot> {
    request: &'request TheSlotRemoval<'slot>,
    slot: String,
}

impl crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_said_before_it_runs::TheRemovalToRun for CompleteTheBoundClonesRemoval<'_, '_> {
    fn run(&self) -> TheRemovalAnswer {
        return complete_the_bound_clones_removal(
            self.request.common_dir,
            self.slot.as_str(),
            crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::the_removals_cancelling(),
            self.request.force,
            self.request.forced_arm,
            self.request.compare_clone_cleanup,
        );
    }
}

/// What:
///  The same step over the pool reads and the slot sources a control answers.
/// Why:
///  A host control may not open the machine's ZFS device,
///  and the intent is the second raw ZFS request this step makes,
///  so every control of it runs through this call and the printed report is the command's own.
///  The mount table is a source too,
///  so a control can prove which read the step makes and which it does not.
///  The target is the directory the planner read from the command's own words,
///  in every spelling Git accepts,
///  so the step and the reading that fills it cannot disagree.
///  A control that scripts the pool,
///  or one whose pool cannot be read,
///  is answered with the proof's own lines rather than with a removal:
///  a control may not open this machine's ZFS device,
///  and the whole removal needs one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = theRemovalWith({ target, commonDir, force, reads, cleanliness, sources });
/// ```
pub fn the_removal_with(
    request: &TheSlotRemoval<'_>,
    readings: &TheRemovalsReadings<'_>,
) -> Option<BoundSlotRemovalAnswer> {
    let slot: String =
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::slot_of(request.target).ok()?;
    // A repository with no record folder holds no bound slot, so the answer is nothing and the mount table is never read:
    // this is every removal in a repository the route has never served.
    let home: PathBuf = home_folder(request.common_dir);
    if !home.is_dir() {
        return None;
    }
    // A record that cannot be read refuses before the mount table is read: it may name this very slot, and Git's own
    //  `-f -f` removal would delete the registration and the slot folder while nothing proved it safe
    //  (`doc/decision/cli-git-alpha-47-release-pass-two-removal-answers.md`).
    let mut binding: BindingReading = read_binding_reading(home.as_path(), slot.as_str());
    if let BindingReading::Unreadable {
        reason,
    } = &binding
    {
        return Some(BoundSlotRemovalAnswer {
            stderr: format!(
                "{}\n",
                unreadable_record_sentence(slot.as_str(), reason.as_str())
            ),
            code: REFUSED_EXIT_CODE,
        });
    }
    // What: whether the record's clone was already set aside for the commit service.
    // Why:  that clone is no longer this slot's, so the slot holds this add's half-filled checkout;
    //  without force the removal refuses and changes nothing,
    //  while with force the binding is dropped and the ordinary removal takes the slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (binding.kind === 'record' && isAGivenUpClone(commonDir, binding.record.cloneDataset)) {
    //   if (!force) return refused(aSetAsideClonesUnforcedRemovalSentence(slot));
    //   dropBinding(home, slot); binding = { kind: 'absent' };
    // }
    // ```
    let records_a_set_aside_clone: bool = match &binding {
        BindingReading::Record(record) => {
            is_a_given_up_clone(request.common_dir, record.clone_dataset.as_str())
        }
        _other => false,
    };
    if records_a_set_aside_clone {
        if !request.force.is_given() {
            return Some(BoundSlotRemovalAnswer {
                stderr: format!(
                    "{}\n",
                    a_set_aside_clones_unforced_removal_sentence(slot.as_str())
                ),
                code: REFUSED_EXIT_CODE,
            });
        }
        if let BindingReading::Record(record) = &binding
            && let Err(said) =
                drop_a_set_aside_clones_binding(home.as_path(), slot.as_str(), record)
        {
            return Some(BoundSlotRemovalAnswer {
                stderr: format!("{said}\n"),
                code: REFUSED_EXIT_CODE,
            });
        }
        binding = BindingReading::Absent;
    }
    let mut at = crate::extra_working_folders_for_one_project::reading_the_state_and_link_of_a_worktree_clone::the_slot_at_with(
        request.common_dir,
        slot.as_str(),
        request.target,
        readings.sources.mounts,
        readings.sources.intents,
    );
    if let SlotRouteState::CannotProve {
        reason,
        stopped_by,
    } = &at.state
        && stopped_by.refuses_a_removal(request.force.is_given())
    {
        return Some(BoundSlotRemovalAnswer {
            stderr: format!(
                "{}\n",
                unproved_slot_sentence(slot.as_str(), reason.as_str(), *stopped_by)
            ),
            code: REFUSED_EXIT_CODE,
        });
    }
    let forced_through: bool = request.force.is_given()
        && matches!(
            &at.state,
            SlotRouteState::CannotProve {
                stopped_by: ProofStoppedBy::ADestructionPlanThatCannotBeRead
                    | ProofStoppedBy::ACloneAtTheStagingFolder,
                ..
            }
        );
    // A pending add with a recorded clone and no mount can still resume. Its lone pointer
    // looks like an ordinary interrupted checkout. Removing just that folder and registration
    // would orphan the dataset when the proof fallback stopped after unmounting (issue 7191).
    let mut unmounted_clone: bool = matches!(
        &at.state,
        SlotRouteState::KnownUnmountedClone { .. }
            | SlotRouteState::PendingAdd {
                phase: Phase::Cloned | Phase::Settling,
                ..
            }
    );
    let whole_clone: bool = forced_through
        || unmounted_clone
        || matches!(
            at.state,
            SlotRouteState::MountedManagedClone { .. } | SlotRouteState::PendingRemoval { .. }
        );
    if !whole_clone {
        return None;
    }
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
    let mut set_aside_line: Option<String> = None;
    if bare_unmounted_clone {
        let known_unmounted: bool = matches!(&at.state, SlotRouteState::KnownUnmountedClone { .. });
        let recorded = match read_the_recorded_binding(request.common_dir, slot.as_str()) {
            Ok(recorded) => recorded,
            Err(stop) => {
                return Some(BoundSlotRemovalAnswer {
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
        let entries: Vec<std::ffi::OsString> =
            match entries_except_the_pointer(recorded.slot_path.as_path()) {
                Ok(names) => names,
                Err(said) => {
                    return Some(BoundSlotRemovalAnswer {
                        stderr: format!(
                            "Nothing was moved in the bare slot folder below the unmounted clone `{slot}`: {said} Nothing was removed. Ways forward: fix what refused the read or rename, then run `git worktree remove -- {slot}` or `git monochromatic-git-policy-cli cancel-worktree-removal -- {slot}` again.\n"
                        ),
                        code: REFUSED_EXIT_CODE,
                    });
                }
            };
        if !entries.is_empty() {
            let checkout: &Path = request.common_dir.parent().unwrap_or(request.common_dir);
            let _recovery_claim = match take_the_removals_claim(request.common_dir, slot.as_str()) {
                Ok(claim) => claim,
                Err(stop) => {
                    return Some(BoundSlotRemovalAnswer {
                        stderr: format!(
                            "The bare slot folder below the unmounted clone `{slot}` was not touched, because this removal could not take the slot's claim: {}\n",
                            stop.message()
                        ),
                        code: REFUSED_EXIT_CODE,
                    });
                }
            };
            match set_aside_entries_below_unmounted_clone(
                checkout,
                request.common_dir,
                slot.as_str(),
                recorded.slot_path.as_path(),
            ) {
                Ok(SetAsideOutcome::NothingToMove) => {}
                Ok(SetAsideOutcome::Moved {
                    folder,
                }) => {
                    set_aside_line = Some(format!(
                        "The entries that lay in the bare slot folder below the unmounted clone `{slot}` were moved to {}, where every one of them is kept until you remove that folder.\n",
                        folder.display()
                    ));
                    if known_unmounted {
                        if let Err(said) = mount_a_clone_at_its_slot(
                            request.common_dir,
                            recorded.clone_dataset.as_str(),
                            recorded.clone_guid,
                            recorded.slot_path.as_path(),
                        ) {
                            return Some(BoundSlotRemovalAnswer {
                                stderr: format!(
                                    "The entries that lay in the bare slot folder below the unmounted clone `{slot}` were moved to {}, where every one of them is kept until you remove that folder. The clone could not be mounted: {said} Nothing was removed. Ways forward: run `git monochromatic-git-policy-cli cancel-worktree-removal -- {slot}` to try the mount again, then inspect your files under that folder before trying removal again.\n",
                                    folder.display()
                                ),
                                code: REFUSED_EXIT_CODE,
                            });
                        }
                        at = crate::extra_working_folders_for_one_project::reading_the_state_and_link_of_a_worktree_clone::the_slot_at_with(
                            request.common_dir,
                            slot.as_str(),
                            request.target,
                            readings.sources.mounts,
                            readings.sources.intents,
                        );
                        unmounted_clone =
                            matches!(&at.state, SlotRouteState::KnownUnmountedClone { .. });
                        if !matches!(&at.state, SlotRouteState::MountedManagedClone { .. }) {
                            return Some(BoundSlotRemovalAnswer {
                                stderr: format!(
                                    "{}The clone `{slot}` still does not read as mounted at its slot after the mount request answered, so nothing was removed. Ways forward: run `git monochromatic-git-policy-cli cancel-worktree-removal -- {slot}` from the main checkout, and inspect your files under the folder named above.\n",
                                    set_aside_line.as_deref().unwrap_or("")
                                ),
                                code: REFUSED_EXIT_CODE,
                            });
                        }
                    }
                }
                Err(refusal) => {
                    let said: String = match refusal {
                        SetAsideRefusal::InUse {
                            why,
                        } => format!(
                            "Nothing was moved in the bare slot folder below the unmounted clone `{slot}`, because a process still works there: {why} Nothing was removed. Ways forward: end those processes, then run `git worktree remove -- {slot}` or `git monochromatic-git-policy-cli cancel-worktree-removal -- {slot}` again."
                        ),
                        SetAsideRefusal::Refused {
                            said,
                        } => format!(
                            "Nothing was moved in the bare slot folder below the unmounted clone `{slot}`: {said} Nothing was removed. Ways forward: fix what refused the read or rename, then run `git worktree remove -- {slot}` or `git monochromatic-git-policy-cli cancel-worktree-removal -- {slot}` again."
                        ),
                    };
                    return Some(BoundSlotRemovalAnswer {
                        stderr: format!("{said}\n"),
                        code: REFUSED_EXIT_CODE,
                    });
                }
            }
        }
    }
    let with_set_aside = |message: String| -> String {
        return match &set_aside_line {
            Some(line) => format!("{line}{message}\n"),
            None => format!("{message}\n"),
        };
    };
    if !request.force.is_given() && unmounted_clone {
        return Some(BoundSlotRemovalAnswer {
            stderr: with_set_aside(an_unmounted_clones_sentence(slot.as_str())),
            code: REFUSED_EXIT_CODE,
        });
    }
    if !request.force.is_given()
        && matches!(&at.state, SlotRouteState::PendingRemoval { .. })
        && !mounted_at_slot
    {
        let standing_plan = match &binding {
            BindingReading::Record(record) => match record.clone_guid {
                Some(guid) => read_an_existing_plan(request.common_dir, guid)
                    .ok()
                    .flatten(),
                None => None,
            },
            _other => None,
        };
        let standing_is_an_unmount_request: bool = match (&binding, standing_plan.as_ref()) {
            (BindingReading::Record(record), Some(_plan)) => match readings
                .sources
                .intents
                .intent_of(record.clone_dataset.as_str())
            {
                Ok(IntentReading::Request(intent)) => intent.operation == MountOperation::Unmount,
                _ => false,
            },
            _other => false,
        };
        let plan_names_a_head_that_may_be_gone: bool = standing_plan.as_ref().is_some_and(|plan| {
            return matches!(
                plan.head,
                HeadWord::Requested | HeadWord::Unknown | HeadWord::Gone
            );
        });
        if !standing_is_an_unmount_request || plan_names_a_head_that_may_be_gone {
            let pending: Option<(&str, DatasetGuid)> = match (&at.state, &binding) {
                (
                    SlotRouteState::PendingRemoval {
                        clone_dataset,
                        ..
                    },
                    BindingReading::Record(record),
                ) => record
                    .clone_guid
                    .map(|guid| return (clone_dataset.as_str(), guid)),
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
            match absence {
                ProvedCloneAbsence::Gone => {}
                ProvedCloneAbsence::Stands => {
                    if !standing_is_an_unmount_request {
                        return Some(BoundSlotRemovalAnswer {
                            stderr: with_set_aside(an_unmounted_clones_sentence(slot.as_str())),
                            code: REFUSED_EXIT_CODE,
                        });
                    }
                }
                ProvedCloneAbsence::Unproved(reason) => {
                    return Some(BoundSlotRemovalAnswer {
                        stderr: with_set_aside(an_unproved_clones_absence_sentence(
                            slot.as_str(),
                            reason.as_str(),
                        )),
                        code: REFUSED_EXIT_CODE,
                    });
                }
            }
        }
    }
    // Git runs its cleanliness proof only while the command carries no force, and this route answers before Git does, so the
    //  same reading has to be made here or a removal would destroy a worktree Git would have kept. A clone found mounted at
    //  its slot is read now, plan or no plan, because a Git command can mount a clone back after an earlier removal was
    //  killed and a person may have worked in it since.
    if !request.force.is_given()
        && mounted_at_slot
        && let BindingReading::Record(record) = &binding
        && let Some(registration) = record.registration_path()
        && let Err(refusal) = request.cleanliness.the_slot_is_clean(
            &crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::TheSlotToCheck {
                slot: request.target,
                registration: registration.as_path(),
                common_dir: request.common_dir,
            },
        )
    {
        return Some(BoundSlotRemovalAnswer {
            stderr: with_set_aside(a_worktrees_cleanliness_sentence(slot.as_str(), &refusal)),
            code: REFUSED_EXIT_CODE,
        });
    }
    // A standing plan is the record of what an earlier run destroyed, so the removal this spelling runs is the one
    //  that resumes it rather than a fresh one that would write a second plan beside it.
    let plan: Option<&std::path::Path> = match &at.state {
        SlotRouteState::PendingRemoval {
            plan,
            ..
        } => Some(plan.as_path()),
        _ => None,
    };
    // The slot holds a whole managed clone, so the wrapper removes it rather than Git. The slot's own report is said
    //  first either way, because it is what proves the step is about this clone; the removal's report or the control's
    //  reading follows it.
    //  A live removal says its lines to the terminal before the removal starts, so a person waiting can tell a removal
    //  that runs from one that hung and a kill leaves a line saying one was running; a control's reading is returned
    //  whole, because nothing runs there to announce.
    let mut stderr: String = the_opening_line(&TheRemovalsOpeningLine {
        target: request.target,
        plan,
        forces: request.force.count(),
        arm: match &readings.reads {
            RemovalReads::Live => TheOpeningLinesArm::Live,
            _ => TheOpeningLinesArm::Refused,
        },
    });
    if let Some(line) = &set_aside_line {
        stderr.push_str(line.as_str());
    }
    // The mount and the plan can change while this command runs.
    // Keep the evidence from the check and replace the advice for an idle worktree.
    at.report.next_safe_action = String::from(
        "Stay out of the worktree until this command finishes. The state and evidence describe the slot before the removal attempt. Follow the removal result. If the command was interrupted, keep its records and inspect the worktree with `git monochromatic-git-policy-cli doctor` before retrying.",
    );
    for line in at.lines() {
        stderr.push_str(line.as_str());
        stderr.push('\n');
    }
    return match &readings.reads {
        RemovalReads::Live => {
            // What: The crate's own stream of this process's standard error, which writes a line on a thread of its own
            //       and gives up at its ceiling rather than hold this call.
            // Why:  A terminal whose reader stopped draining must cost the person the line and never the removal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const notices = new StandardErrorOffTheCallingThread();
            // ```
            let mut notices: crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_off_the_calling_thread::StandardErrorOffTheCallingThread<
                crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_off_the_calling_thread::StandardErrorHand,
            > = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_off_the_calling_thread::StandardErrorOffTheCallingThread::new();
            let answer: TheRemovalAnswer = say_then_run_the_removal(TheRemovalSaidBeforeItRuns {
                said: stderr.as_str(),
                said_to: &mut notices,
                the_removal: &CompleteTheBoundClonesRemoval {
                    request,
                    slot: slot.clone(),
                },
            });
            Some(BoundSlotRemovalAnswer {
                stderr: format!("{}\n", answer.lines),
                code: answer.code,
            })
        }
        scripted => {
            // A control answers the pool itself, and the whole removal needs this machine's device, so a control reads
            //  what a removal would prove and lose rather than removing anything.
            stderr.push_str(
                the_removals_reading(request.common_dir, slot.as_str(), scripted).as_str(),
            );
            Some(BoundSlotRemovalAnswer {
                stderr,
                code: REFUSED_EXIT_CODE,
            })
        }
    };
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
    record: &crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord,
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
            "the binding record {} names the clone `{}` that was set aside for the commit service, and the record could not be dropped ({error}), so the removal did not run. Ways forward: fix what the error names and run `git worktree remove` again",
            path.display(),
            record.clone_dataset
        )),
    };
}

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
        RemovalReads::ScriptedWithProbe {
            probe,
            ..
        } => *probe,
        RemovalReads::Scripted(_pool) => {
            return ProvedCloneAbsence::Unproved(String::from(
                "this control's pool answers no dataset absence read",
            ));
        }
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
fn the_removals_reading(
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

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_of_a_bound_clone_tests.rs"]
mod tests;
