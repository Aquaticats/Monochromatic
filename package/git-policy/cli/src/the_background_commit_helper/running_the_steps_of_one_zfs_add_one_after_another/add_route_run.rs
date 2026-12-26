//! What:
//!  The ZFS add route's entry point and runner:
//!  the gate,
//!  the preflight,
//!  the claim,
//!  the phases a resume continues from,
//!  and the end that repairs the new worktree and hands its trash over.
//! Why:
//!  The wrapper's one add path asks this before it builds a ladder,
//!  and the ordinary path keeps every add on another filesystem,
//!  another checkout dataset,
//!  or whose source the fill's own restore would refuse,
//!  exactly as it was
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 10,
//!  and `crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_source_the_restore_cannot_prove` for the sources the route leaves
//!  to the ladder until the removal's writing path is reachable:
//!  its Git settle is plan step 16's,
//!  and no command of this release reaches it).
//!  An add the route declines after its gate says so in one line,
//!  before the ladder serves it,
//!  naming the check that declined it,
//!  what that check found,
//!  and the route the slot takes instead,
//!  because a decline that said nothing left a person taking Git's own checkout
//!  for a clone (issue 6680).
//!  A failed or killed add keeps the claim,
//!  the slot and the locked registration,
//!  and the next add at the slot reads the record's phase and continues from it
//!  (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  A0 to A12 and W5 and W6 of the fourth check).
//!  The fallback that finishes a failed add with Git's own checkout is step 11's,
//!  so this release refuses nothing it cannot resume.
//!  The record's own writes and checks are `add_route_run_record.rs`'s,
//!  the end is `add_route_run_end.rs`'s,
//!  and this file is the path between them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const finished = runAZfsAdd(realGit, args, overlay, facts); // null: the ordinary add, with the decline's line said
//! ```

use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_preflight::{
    Preflight,
    preflight_the_add,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_decline::{
    Answered,
    Decline,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_gate::{
    RouteFacts,
    RouteGate,
    ignored_roots_only_in_the_linked_worktree,
    the_routes_add_answered,
};
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::set_no_clone_reason;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::{
    AddNames,
    Stops,
};
use super::add_route_run_chosen_route::{
    RunTheChosenRoute,
    require_the_managed_lock,
};
use super::add_route_run_end::finish_the_add;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_run_record::{
    fresh_the_record,
    resume_the_record,
    the_claims_generation,
    verify_the_slot_identity,
};
use super::add_proof_attempts::{
    AttemptEnd,
    run_proof_attempts,
};
use super::add_proof_settle::{
    ResumedSettle,
    resume_a_proof_settle,
};
use super::add_proof_set_the_refused_clone_aside::ask_for_the_set_aside_clones;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::TheLiveDevice;
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::CopyFacts;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_slot_and_registration::step_git;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::{
    RecordRefusalAtTheFile,
    read_binding,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    home_folder,
    open_or_create_home,
};
use super::add_route_claim::take_the_claim;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_record_of_a_handed_on_removal::{
    end_the_record,
    the_line_of_a_handed_on_removal,
};
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::LiveMountedDatasets;
use super::add_route_report::{end_step_with, the_refusal_of_a_slot_left_settling, report_zfs_attempt, served_lines_after_the_claim};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::PendingTrash;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin_step;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave;
use std::ffi::OsString;
use std::path::PathBuf;

/// The line a filled clone prints,
/// unless the person asked for no lines.
pub const FILLED_NOTE: &str = "monochromatic-git-policy-cli: made the worktree as a ZFS clone of the main checkout; the copied Git administration was exchanged for the saved pointer and left in the wrapper's trash.\n";

/// What:
///  Run the ZFS route for one add,
///  or leave it to the ordinary path.
/// Why:
///  `None` is the answer for every add the route does not serve,
///  which is every add on another filesystem,
///  every add in a checkout that is not the design's dataset,
///  and every add whose source the fill's own restore would refuse until the settle that cleans up after it lands
///  (`crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_source_the_restore_cannot_prove`).
///  A decline after the gate prints one line first,
///  naming the check that declined the add,
///  what it found,
///  and the route the slot takes instead,
///  so a person never takes Git's own checkout for a clone.
pub fn run_a_zfs_add(
    real_git: &std::path::Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
    facts: &CopyFacts,
) -> Option<ForwardedRun> {
    let (common_dir, linked_root): (&std::path::PathBuf, Option<&std::path::PathBuf>) = match &facts
        .identity
    {
        WorktreeIdentity::MainWorktree {
            common_dir,
            ..
        } => (common_dir, None),
        WorktreeIdentity::LinkedWorktree {
            common_dir,
            worktree_root,
            ..
        } => (common_dir, Some(worktree_root)),
        _ => {
            set_no_clone_reason(String::from(
                "the add does not run in the main checkout or a linked worktree of its repository",
            ));
            return None;
        }
    };
    let destination: &std::path::Path = facts.destination.as_deref()?;
    let plan: &crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan = facts.add_plan.as_ref()?;
    let route: RouteFacts =
        match the_routes_add_answered(&facts.identity, destination, &LiveMountedDatasets) {
            Ok(RouteGate::NotThisRoute(reason)) => {
                set_no_clone_reason(reason);
                return None;
            }
            Ok(RouteGate::Served(found)) => found,
            Err(reason) => {
                return Some(ForwardedRun::Failed {
                    stderr: format!("monochromatic-git-policy-cli: {reason}\n"),
                    code: REFUSED_EXIT_CODE,
                });
            }
        };
    // The account companion runs in this add's own process, after the gate above and before the claim,
    // so a refusal leaves no managed object (`doc/decision/cli-git-zfs-start-probe.md`, Q-a and Q6).
    // Its runtime folder is read here, once, and handed to the check as an input: a variable that names no folder,
    // or a folder that is not a directory, refuses the managed attach in the same words a person already reads.
    let runtime = crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::the_accounts_runtime_folder()?;
    if !crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::the_managed_attach_may_go_ahead(&runtime, facts.quiet) {
        return None;
    }
    let context: GitContext = GitContext {
        real_git: real_git.to_path_buf(),
        overlay: overlay.to_vec(),
        global_prefix: Vec::new(),
        common_dir: Some(common_dir.clone()),
        step_record: CurrentStepRecord::nothing(),
    };
    if let Some(linked) = linked_root {
        let missing: Vec<Vec<u8>> = match ignored_roots_only_in_the_linked_worktree(
            &context,
            linked.as_path(),
            route.source_root.as_path(),
        ) {
            Ok(found) => found,
            Err(reason) => {
                let decline: Decline = Decline::a_linked_worktree_with_ignored_entries_of_its_own(
                    format!("the list could not be read ({reason})"),
                );
                return report_zfs_attempt(
                    common_dir,
                    facts.quiet,
                    move || -> Result<Answered<Vec<String>>, StepRefusal> {
                        return Ok(Answered::Declined(decline));
                    },
                );
            }
        };
        if !missing.is_empty() {
            let shown: Vec<String> = missing
                .iter()
                .map(|root| return String::from_utf8_lossy(root.as_slice()).into_owned())
                .collect();
            let decline: Decline =
                Decline::a_linked_worktree_with_ignored_entries_of_its_own(shown.join(", "));
            return report_zfs_attempt(
                common_dir,
                facts.quiet,
                move || -> Result<Answered<Vec<String>>, StepRefusal> {
                    return Ok(Answered::Declined(decline));
                },
            );
        }
    }
    return report_zfs_attempt(
        common_dir,
        facts.quiet,
        RunTheChosenRoute {
            route: &route,
            plan,
            context: &context,
            real_git,
            arguments,
            overlay,
            run: run_the_route,
        },
    );
}

/// What:
///  The route's own run,
///  whose served add is the lines the person reads
///  and whose decline is the add the route gives up after its gate.
/// Why:
///  A source decline precedes the claim.
///  A decline for a retained root identity requires the claim while the slot is checked.
///  Both leave no new binding and pass the person's own lock words to Git.
fn run_the_route(
    route: &RouteFacts,
    plan: &crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan,
    context: &GitContext,
    real_git: &std::path::Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
) -> Result<Answered<Vec<String>>, StepRefusal> {
    let stops: Stops = Stops::from_environment().map_err(StepRefusal::refused)?;
    // The release opens the kernel's device behind the compatibility gate, as it always did.
    let devices: TheLiveDevice = TheLiveDevice;
    let answered: Answered<Preflight> = end_step_with(
        begin_step("zfsPreflight"),
        preflight_the_add(route, plan, context, &devices),
    )?;
    // What: the match hands a served preflight on and returns a decline as it stands, ...
    let preflight: Preflight = match answered {
        Answered::Served(preflight) => preflight,
        Answered::Declined(decline) => return Ok(Answered::Declined(decline)),
    };
    // What: the line about a handed-on removal of this slot,
    // read before this add writes the binding of the clone it fills.
    // Why: the record names the clone the removal destroyed,
    // and this add is about to write the binding of the clone that replaces it,
    // so a read after that write would see a slot whose clone is not the record's and say nothing.
    // The record is this slot's while the slot still holds no clone of this add's,
    // which is exactly the state a person runs the add in (`the_record_of_a_handed_on_removal.rs`).
    // The record itself ends after the last step that can refuse,
    // so an add that refused or was killed leaves it for the next command of that slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handedOn = theLineOfAHandedOnRemoval(route.commonDir, route.slot);
    // ```
    let handed_on: Vec<String> =
        match the_line_of_a_handed_on_removal(route.common_dir.as_path(), route.slot.as_str()) {
            Some(line) => vec![line],
            None => Vec::new(),
        };
    let home: std::fs::File = match open_or_create_home(route.common_dir.as_path()) {
        Ok(home) => home,
        Err(error) => {
            return Err(StepRefusal::refused(format!(
                "the wrapper's record folder under {} cannot be opened ({error})",
                route.common_dir.display()
            )));
        }
    };
    let home_path: PathBuf = home_folder(route.common_dir.as_path());
    let mut claim = take_the_claim(home_path.as_path(), route.slot.as_str())?;
    let existing = match read_binding(home_path.as_path(), route.slot.as_str()) {
        Ok(found) => Some(found),
        Err(RecordRefusalAtTheFile::Missing) => None,
        Err(refusal) => {
            return Err(StepRefusal::refused(
                refusal.message(&home_path.join(format!("{}.binding", route.slot))),
            ));
        }
    };

    // The slot claim covers the name check and all evidence for an ordinary fallback.
    if let Some(decline) = super::a_slot_that_already_has_a_root_record::check_the_slot_before_add(
        route,
        &preflight.device,
        existing.is_some(),
    )? {
        // Return to Git only after the claim is released.
        if let Err(error) = claim.release() {
            return Err(StepRefusal::refused(format!(
                "the add could not release its claim on {} ({error:?}). Inspect the worktree before another add. No new clone was requested",
                route.slot
            )));
        }
        return Ok(Answered::Declined(decline));
    }

    // Both a new clone and a resume need the wrapper's lock. All ordinary
    // Git fallbacks have already returned with the user's options intact.
    require_the_managed_lock(arguments)?;
    let generation = the_claims_generation(home_path.as_path(), route.slot.as_str())?;
    let fresh = existing.is_none();
    let mut record: BindingRecord = match existing {
        Some(found) => resume_the_record(route, plan, arguments, found, generation)?,
        None => fresh_the_record(route, plan, arguments, &preflight, &home, generation)?,
    };
    let names: AddNames = AddNames {
        nonce: record.nonce.clone(),
        origin_snapshot: record.origin_snapshot.clone(),
        clone_dataset: record.clone_dataset.clone(),
        request: record.request.clone(),
    };
    let steps: Steps<'_> = Steps {
        route,
        names: &names,
        source: &preflight.source,
        plan,
        context,
        home: &home,
        home_path: home_path.as_path(),
        device: &preflight.device,
        checkout_guid: preflight.checkout_guid,
        pool_guid: preflight.pool_guid,
        arguments,
        real_git,
        overlay,
        quiet: plan.quiet,
        stops: &stops,
        out: std::cell::RefCell::new(preflight.warnings.clone()),
        holder_wait: TheWaitForAHolderToLeave::for_an_add(),
    };
    // What: continue the proof settle a killed add left before any phase check reads the record, ...
    // Why:  the marker names whether the killed command was retrying, falling back, or filling a kept clone,
    //  and a fallback finishes the worktree with Git's own checkout at this same slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resumed = resumeAProofSettle(steps, record);
    // ```
    let mut resumed_trash: Option<Option<PendingTrash>> = None;
    match resume_a_proof_settle(&steps, &mut record)? {
        ResumedSettle::Nothing => {}
        ResumedSettle::Filled(trash) => resumed_trash = Some(trash),
        ResumedSettle::FellBack(lines) => {
            ask_for_the_set_aside_clones(&steps, &record);
            return served_lines_after_the_claim(&mut claim, &steps, lines, route.slot.as_str());
        }
    }
    if resumed_trash.is_none() {
        if record.phase == Phase::Filled {
            // The slot is a whole worktree, and a person reads its state, its dataset and the one next safe action rather
            // than a guess between a deleted worktree and a pending add
            // (`doc/planning/cli-git-zfs-worktree-design-proposal.md`, "Unmounted, pruned or moved worktrees"; step 12).
            let slot = crate::extra_working_folders_for_one_project::reading_the_state_and_link_of_a_worktree_clone::the_slot_at(
                route.common_dir.as_path(),
                route.slot.as_str(),
                route.destination.as_path(),
            );
            let mut message: String = format!(
                "the worktree {} is already a whole ZFS clone, and Git refuses a second worktree at a slot that holds one. Nothing was added; the slot's state follows.",
                route.destination.display()
            );
            for line in slot.lines() {
                message.push('\n');
                message.push_str(line.as_str());
            }
            return Err(StepRefusal::refused(message));
        }
        if record.phase == Phase::Settling {
            return Err(StepRefusal::refused(the_refusal_of_a_slot_left_settling(
                route.destination.as_path(),
                route.slot.as_str(),
                &record,
            )));
        }
        let phase_before: Phase = record.phase;
        match phase_before {
            // The scan decides first: at phase `claimed` or `slot` Git's own add may
            // already have run and left a registration, and only a scan that finds
            // nothing lets the slot be verified and Git run again.
            Phase::Claimed | Phase::Slot => {}
            // Before the intent is written the slot must be the underlay the
            // registration names; from the intent on, a handler may have mounted the
            // clone there, and the design compares the mount's source instead.
            Phase::Cloned => {
                let mounted: Option<
                    crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::attached_mount_identity::MountIdentity,
                > = crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at(
                    route.destination.as_path(),
                    record.clone_dataset.as_str(),
                )
                .map_err(StepRefusal::refused)?;
                if mounted.is_none() {
                    verify_the_slot_identity(&steps, &record)?;
                }
            }
            Phase::Registered | Phase::Snapshotted => verify_the_slot_identity(&steps, &record)?,
            _mounted => {}
        }
        if phase_before == Phase::Claimed || phase_before == Phase::Slot {
            end_step_with(begin_step("zfsRegistration"), step_git(&steps, &mut record))?;
        }
    }
    let trash: Option<PendingTrash> = match resumed_trash {
        Some(trash) => trash,
        None => match run_proof_attempts(&steps, &mut record)? {
            AttemptEnd::Filled(trash) => trash,
            AttemptEnd::FellBack(lines) => {
                ask_for_the_set_aside_clones(&steps, &record);
                return served_lines_after_the_claim(
                    &mut claim,
                    &steps,
                    lines,
                    route.slot.as_str(),
                );
            }
        },
    };
    end_step_with(
        begin_step("zfsFinish"),
        finish_the_add(&steps, trash, &mut record),
    )?;
    // The worktree stands, so the service may look through what this add set aside without reading the disk beside it.
    ask_for_the_set_aside_clones(&steps, &record);
    // What: authorize only a new, finished add before releasing its claim.
    // Why: a resumed add could have started under rules that never allowed automatic removal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fresh) recordClone(common, destination, binding)
    // ```
    if fresh && let Err(reason) = crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::record_clone(&route.common_dir, &route.destination, &record) {
        steps.out.borrow_mut().push(format!("monochromatic-git-policy-cli: this clone will need manual removal because its creation record could not be saved ({reason})\n"));
    }
    if let Err(error) = claim.release() {
        return Err(StepRefusal::refused(format!(
            "the claim on {} cannot be released ({error:?}); the worktree is whole and the claim's own liveness rule lets the next add go on",
            route.slot
        )));
    }
    let mut lines: Vec<String> = steps.out.borrow().clone();
    // What: the line about a handed-on removal of this slot,
    // read while the slot still holds no clone of this add's.
    // Why: the add of a slot is the command the owner's answer of 2026-12-01 gives the record's end to,
    // and the record is read here,
    // after the last step that can refuse,
    // so a person reads it about the slot they have just filled and the add goes on
    // (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
    // "Whether a later command says that a removal handed on to a new program finished").
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(...handedOn); endTheHandedOnRecord(route.commonDir, route.slot);
    // ```
    lines.extend(handed_on);
    let _ended: Result<(), String> =
        end_the_record(route.common_dir.as_path(), route.slot.as_str());
    if !plan.quiet {
        lines.push(String::from(FILLED_NOTE));
    }
    // What: `Answered::Served(lines)` hands back every line a served add printed, ...
    return Ok(Answered::Served(lines));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_route_run_tests.rs"]
mod tests;
