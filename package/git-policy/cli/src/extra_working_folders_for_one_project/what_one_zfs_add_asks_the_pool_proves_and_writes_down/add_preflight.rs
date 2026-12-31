//! What:
//!  The route's preflight:
//!  everything A0 proves before the claim writes anything,
//!  and the sources it declines the whole route for.
//! Why:
//!  A0 is one step with no write,
//!  so its checks live together and the runner calls them once and hands what they proved to every step after it
//!  (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  A0).
//!  The handler's readiness and the source's eligibility are the two facts a later step cannot re-read cheaply,
//!  and the delegation is read here because a granted permission no later step can repair
//!  (`super::add_grants`).
//!  A source the fill's own restore would refuse is not this route's yet:
//!  nothing of this release settles a failed restore at a slot,
//!  so the claim,
//!  the clone and the snapshot would stay
//!  (`super::add_source_the_restore_cannot_prove`,
//!  and `SPEC.md`,
//!  "What this release does not yet do").
//!  The preflight declines such a source and the add reaches the ladder,
//!  which settles its own failed restore and falls back to Git's own checkout.
//!  A decline carries the one line a person reads for it,
//!  which names the check and what it found (`crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_decline`),
//!  because a declined add that said nothing left a person with Git's own checkout,
//!  which is not a clone (issue 6680).
//!  That answer is judged before the route's own invocation rules,
//!  so the person's `--lock`,
//!  `--reason` or `--checkout` reaches the ladder with the add instead of
//!  failing in a rule of a route that is not serving it (issue 6453).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const preflight = preflightTheAdd(route, plan, context); // declined: the ordinary add, with its line
//! ```

use super::add_plan_stop::refuse_while_a_plan_stands;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_decline::{
    Answered,
    Decline,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_gate::RouteFacts;
use super::add_zfs::{
    OpenedDevice,
    TheDeviceOpened,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::{
    check_outcome::CheckOutcome,
    zfs_checks_dataset_properties::check_dataset,
    zfs_checks_dataset_roles::DatasetFacts,
    zfs_checks_dataset_roles::DatasetRole,
    zfs_checks_reading::Reading,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::{
    SnapshotSource,
    snapshot_blocker,
    source_or_dirty_with_tracked_proof,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source_refusal::RefusalKind;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusalKind;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::StepRefusal;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs_pool_answers::ObjectIdentity;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::CloneObjectFacts;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_readiness::{
    ReadinessExpectation,
    ReadinessRecord,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_readiness_admission::admit_attach;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_readiness_file::ReadinessFile;
use std::os::unix::fs::MetadataExt as _;
use std::path::PathBuf;

/// What:
///  Everything the preflight proves before the claim.
/// Why:
///  A0 writes nothing,
///  and each of its answers is handed to the steps rather than read twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Preflight = { source: SnapshotSource; device: OpenedDevice; checkoutGuid: DatasetGuid; poolGuid: DatasetGuid; warnings: string[] };
/// ```
pub(crate) struct Preflight {
    /// The proven clean source.
    pub(crate) source: SnapshotSource,
    /// The device opened behind the gate.
    pub(crate) device: OpenedDevice,
    /// The checkout dataset's GUID.
    pub(crate) checkout_guid: DatasetGuid,
    /// The pool's GUID.
    pub(crate) pool_guid: DatasetGuid,
    /// The lines the add prints and goes on past,
    /// which a delegation missing a permission only a removal uses earns.
    pub(crate) warnings: Vec<String>,
}

/// Prove the supported form,
/// the source,
/// the datasets,
/// the account's delegation,
/// the handler's readiness and the destination,
/// or decline the route when the source holds a path,
/// which the fill's restore would refuse.
/// The device comes from the caller's own answer,
/// so a host control proves every step after it without opening this machine's `/dev/zfs`.
///
/// # Errors
/// The sentence each refusal prints,
/// which names the check and the way forward.
pub(crate) fn preflight_the_add(
    route: &RouteFacts,
    plan: &AddPlan,
    context: &GitContext,
    devices: &dyn TheDeviceOpened,
) -> Result<Answered<Preflight>, StepRefusal> {
    let identity: WorktreeIdentity = WorktreeIdentity::MainWorktree {
        common_dir: route.common_dir.clone(),
        git_dir: route.git_dir.clone(),
        worktree_root: route.source_root.clone(),
    };
    // What:
    //  A checkout with uncommitted edits is a source too.
    // Why:
    //  The clone route restores the copy to the commit the caller asked for, so it
    //  serves the same adds the ladder's other rungs serve
    //  (`doc/planning/cli-git-zfs-dirty-main-restore-on-rung-1-design.md`,
    //  "The restore").
    //  This replaces the interim of 2026-11-19 (issue 6452), which sent such an add
    //  to rung 3 until this step landed.
    let (source, tracked_proof_passed): (SnapshotSource, bool) =
        match source_or_dirty_with_tracked_proof(context, &identity) {
            Ok(found) => found,
            // What: a state of the main checkout somebody else made makes the route decline to the ladder, which finishes the add with Git's own checkout.
            // Why:  the clone would carry that state or the fill's restore does not prove it, while Git's own checkout of the commit writes the new worktree.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (refusal.kind is a state of the main checkout) return declined(aSourceWithAStateACloneCannotCarry(check, refusal.reason));
            // ```
            Err(refusal) => {
                let found: String = format!(
                    "the main checkout cannot be the source of a clone: {}",
                    refusal.reason
                );
                match refusal.kind {
                    RefusalKind::Unclean(CleanRefusalKind::OperationInProgress("MERGE_HEAD")) => {
                        return Ok(Answered::Declined(
                            Decline::a_source_with_a_state_a_clone_cannot_carry(
                                "the source has an unfinished merge:",
                                found,
                            ),
                        ));
                    }
                    RefusalKind::ChangedAttributes => {
                        return Ok(Answered::Declined(
                            Decline::a_source_with_a_state_a_clone_cannot_carry(
                                "the source has a changed .gitattributes:",
                                found,
                            ),
                        ));
                    }
                    RefusalKind::Unclean(
                        CleanRefusalKind::OperationInProgress(_)
                        | CleanRefusalKind::Unmerged
                        | CleanRefusalKind::IntentToAdd
                        | CleanRefusalKind::SkipWorktree
                        | CleanRefusalKind::AssumeUnchanged,
                    ) => {
                        return Ok(Answered::Declined(
                            Decline::a_source_with_a_state_a_clone_cannot_carry(
                                "the source holds a state of the main checkout:",
                                found,
                            ),
                        ));
                    }
                    _ => return Err(StepRefusal::refused(found)),
                }
            }
        };
    if let Some(reason) = snapshot_blocker(&source) {
        return Err(StepRefusal::refused(format!(
            "the main checkout cannot be the source of a clone: {reason}"
        )));
    }
    if !source.trash_ignored {
        return Err(StepRefusal::refused(String::from(
            "the place the add sets the copied Git administration aside in, `.claude/cli-git-trash`, is not ignored by this repository's Git, so the new worktree would carry an untracked folder. Ways forward: add that path to `.gitignore` or `.git/info/exclude`, then run the add again",
        )));
    }
    verify_the_slot_parent(route)?;
    // What:
    //  A source whose copy the fill's restore would end after the clone is made
    //  makes the route decline instead of failing the add.
    // Why:
    //  Nothing of this release settles a failed restore at a slot,
    //  so the claim,
    //  the locked registration,
    //  the mounted clone and the origin snapshot would stay;
    //  the ladder's own restore destroys its stage and lets Git's checkout make
    //  the worktree
    //  (`super::add_source_the_restore_cannot_prove`).
    //  A question that could not be answered declines the same way:
    //  an unproven source is not this route's either.
    //  The checks above come first so every refusal a person can act on keeps its
    //  sentence;
    //  the device is opened after this, so a declined add asks it nothing.
    match super::add_source_the_restore_cannot_prove::reasons_the_restore_cannot_prove_when(
        &source,
        tracked_proof_passed,
    ) {
        Ok(reasons) if reasons.is_empty() => {}
        Ok(reasons) => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug("addPreflight", format!("the route declines a source its own restore cannot prove ({} reasons, the first {:?})", reasons.len(), reasons.first()).as_str());
            // What: `Answered::Declined(..)` hands the runner the decline and the line a person reads for it, ...
            return Ok(Answered::Declined(
                Decline::a_source_the_restore_cannot_prove(reasons),
            ));
        }
        Err(reason) => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "addPreflight",
                format!("the route declines a source whose shapes it could not read ({reason})")
                    .as_str(),
            );
            // What: the same decline for a question the proof could not answer, ...
            return Ok(Answered::Declined(
                Decline::a_source_the_proof_could_not_read(reason),
            ));
        }
    }
    let device: OpenedDevice = devices.open().map_err(StepRefusal::refused)?;
    let checkout: ObjectIdentity = device
        .identity_of(route.checkout_dataset.as_str())
        .map_err(StepRefusal::refused)?;
    let pool_guid: DatasetGuid = device
        .pool_guid(route.pool.as_str())
        .map_err(StepRefusal::refused)?;
    let container_facts: CloneObjectFacts = match device.facts_of(route.container_dataset.as_str())
    {
        Ok(facts) => facts,
        Err(reason) => {
            return Err(StepRefusal::refused(format!(
                "{reason}; the clone container {} the design places beside the checkout does not answer, so the route's layout is half-made. Ways forward: mount the container's dataset as setup does, then run the add again",
                route.container_dataset
            )));
        }
    };
    // What:
    //  The standing plan's stop stands here, after the device is open.
    // Why:
    //  The command the person reads beside a plan needs the clone the pool can
    //  find, which is a request through this device,
    //  so a plan that stops the add no longer stops it before the device opens
    //  (`doc/planning/cli-git-zfs-step-10-open-choices.md`,
    //  "What 2C costs").
    //  It stands before the container's properties are judged, because a plan
    //  that still names this clone is about the work this add would collide
    //  with, and both reads sit before the first write.
    refuse_while_a_plan_stands(route, &device)?;
    let container: DatasetFacts = DatasetFacts {
        role: DatasetRole::Container,
        name: String::from(route.container_dataset.as_str()),
        reading: Reading::Read(container_facts),
    };
    // What:
    //  The container's own properties are judged here, before any write.
    // Why:
    //  A clone inherits them, so a container that is not `legacy`,
    //  mounts automatically,
    //  or carries set-user-ID or device nodes gives every clone below it the
    //  same fault,
    //  and the design refuses that before a claim, a slot, a registration, a
    //  snapshot or a clone is written
    //  (`doc/decision/cli-git-zfs-clone-inherits-legacy-from-the-container.md`).
    refuse_a_container_that_cannot_serve_clones(&container)?;
    let warnings: Vec<String> =
        super::add_grants::refuse_without_the_decided_grants(&device, route)?;
    admit_the_handler(route)?;
    let _ = plan;
    // What: `Answered::Served(..)` wraps the facts every step after the claim reads, ...
    return Ok(Answered::Served(Preflight {
        source,
        device,
        checkout_guid: checkout.guid,
        pool_guid,
        warnings,
    }));
}

/// What:
///  The refusal for a container whose properties the design does not serve for the clones below it.
/// Why:
///  `doctor` already judges a container against exactly these properties,
///  and the add must judge the same container the same way rather than grow a second check that could disagree
///  (`doc/planning/cli-git-zfs-clone-mountpoint-without-the-forbidden-grant.md`,
///  Choice 2);
///  the sentence names the container,
///  the property and the value it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = checkDataset({ role: 'container', name: container, reading: { kind: 'read', value: facts } });
/// if (outcome.kind !== 'pass') throw new Error(outcome.detail + waysForward);
/// ```
fn refuse_a_container_that_cannot_serve_clones(facts: &DatasetFacts) -> Result<(), StepRefusal> {
    let container: &str = facts.name.as_str();
    // What: the container's name quoted for a shell, because one sentence prints it inside a `zfs get` command.
    // Why:  a dataset name may hold a space (OpenZFS's `valid_char`, `module/zcommon/zfs_namecheck.c`), and a name printed
    //       bare is a word a shell splits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedContainer = shellQuote(container);
    // ```
    let operand_container: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(container.as_bytes());
    let answer: CheckOutcome = check_dataset(facts);
    return match answer {
        CheckOutcome::Pass {
            ..
        } => Ok(()),
        CheckOutcome::Finding {
            detail,
            ..
        } => Err(StepRefusal::refused(format!(
            "the clone container cannot serve this add: {detail}. No claim, slot, Git registration, snapshot or clone was written. Ways forward: as root, set that property of `{container}` to the value the sentence names, then run the add again"
        ))),
        CheckOutcome::Unknown {
            reason,
        } => Err(StepRefusal::refused(format!(
            "the clone container `{container}` cannot be judged from this account: {reason}. No claim, slot, Git registration, snapshot or clone was written. Ways forward: as root, read the container's properties (`zfs get mountpoint,canmount,setuid,devices {operand_container}`), then run the add again"
        ))),
        CheckOutcome::Hint {
            ..
        } => Ok(()),
    };
}

/// Verify the folder the slot goes in,
/// when it stands.
fn verify_the_slot_parent(route: &RouteFacts) -> Result<(), StepRefusal> {
    let parent: PathBuf = route.worktrees_parent();
    let metadata: std::fs::Metadata = match std::fs::symlink_metadata(parent.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(StepRefusal::refused(format!(
                "the worktrees folder {} cannot be examined ({error})",
                parent.display()
            )));
        }
    };
    if !metadata.is_dir() {
        return Err(StepRefusal::refused(format!(
            "the worktrees folder {} is no folder",
            parent.display()
        )));
    }
    // SAFETY: `geteuid` reads this process's own identity and has no preconditions.
    let ours: u32 = unsafe { libc::geteuid() };
    if metadata.uid() != ours {
        return Err(StepRefusal::refused(format!(
            "the worktrees folder {} belongs to account {}, and this is account {ours}",
            parent.display(),
            metadata.uid()
        )));
    }
    return Ok(());
}

/// Require a current handler readiness report for this boot,
/// pool and checkout.
fn admit_the_handler(route: &RouteFacts) -> Result<(), StepRefusal> {
    let boot: String = match std::fs::read_to_string("/proc/sys/kernel/random/boot_id") {
        Ok(boot) => boot,
        Err(error) => {
            return Err(StepRefusal::refused(format!(
                "this boot's identifier cannot be read ({error}), so the handler's readiness cannot be judged"
            )));
        }
    };
    let answer: Option<ReadinessRecord> = match ReadinessFile::live().read() {
        Ok(answer) => answer,
        Err(refusal) => return Err(StepRefusal::refused(refusal.message())),
    };
    let Some(record) = answer else {
        return Err(StepRefusal::refused(format!(
            "no handler readiness report stands for this boot, so no attach is admitted ({}). Ways forward: start the boot unit's `boot-reconcile` and run the add again",
            ReadinessFile::live().record().display()
        )));
    };
    let checkout: String = route.source_root.display().to_string();
    let expectation: ReadinessExpectation<'_> = ReadinessExpectation {
        boot: boot.trim(),
        pool: route.pool.as_str(),
        checkout: checkout.as_str(),
    };
    return match admit_attach(&record, &expectation) {
        Ok(()) => Ok(()),
        Err(refusal) => Err(StepRefusal::refused(refusal.message())),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_preflight_tests.rs"]
mod tests;
