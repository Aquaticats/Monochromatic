//! What:
//!  The proof-refusal fallback:
//!  releasing the managed lock,
//!  running Git's own checkout in the kept slot,
//!  removing the add's records and naming the route that made the worktree.
//! Why:
//!  The accepted decision of 2026-11-22 requires a refused add to destroy only what it made and recorded,
//!  finish with Git's own checkout at the same slot,
//!  and say which route made the worktree and why the first was abandoned
//!  (`doc/decision/cli-git-zfs-dirty-main-restore-fallback-proof-window-and-slot.md`).
//!  Issue 6974 bounds how many times the proof is tried before this fallback,
//!  and the last line it prints gives advice a person can follow at the same name.
//!  The fallback is split from the retry settle so each file holds one settle's order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = await finishWithGitsOwnCheckout(steps, record, reason);
//! ```

use super::add_proof_retry::{
    PROOF_ATTEMPT_BOUND,
    SettleNext,
    fallback_failed_line,
    fallback_route_line,
    remove_settle_marker,
    settle_marker_tree,
};
use super::add_proof_kept_clone::{
    a_verified_mounted_clone_is_held,
    keep_the_clone_and_finish_the_worktree,

};
use super::add_proof_objects::{
    TheRecordedClone,
    destroy_the_added_objects,
    remove_a_record,
};
use super::add_proof_untouched_clone::{
    AsItWasMade,
    unmount_the_added_clone_if_nobody_wrote_into_it,
};
use super::add_proof_set_the_refused_clone_aside::{
    AsideEnd,
    set_the_refused_clone_aside,
};
use super::add_route_report::end_step_with;
use crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding::bind_registration;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
    write_the_record,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_finish_git_checkout::checkout_like_git_with;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::{
    capture_name,
    clone_written_name,
    marker_name,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_git::RouteGit;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::FolderIdentity;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::{
    Phase,
    SettleReason,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::clone_destruction_proof::{
    CloneDestructionProof,
    TheLiveCloneAnswer,
    prove_the_recorded_clone_is_gone,
};
/// Import the question whether a clone is one an add set aside for the commit service.
/// What:
///  `is_a_given_up_clone` reads the set-aside clones' records and answers whether one names this dataset.
/// Why:
///  A resumed fallback whose clone was already set aside must not set it aside a second time,
///  because the clone is no longer this slot's and the checkout may have written into the slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAGivenUpClone } from './givenUpCloneRecords';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::is_a_given_up_clone;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::lock_installation::{
    InstallAnswer,
    write_the_lost_lock,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::lock_release::release_the_managed_lock;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::recorded_lock_facts::read_the_recorded_facts;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    clone_inventory_name,
    home_folder,
    origin_inventory_name,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::PendingTrash;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin_step;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What became of the clone whose worktree Git's own checkout is about to fill.
///  An `enum` is one of several shapes,
///  like a TypeScript union.
/// Why:
///  The managed lock is released on the word that the clone was destroyed,
///  or that it was set aside and is this worktree's no longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheClonesFate = 'destroyed' | 'set-aside';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TheClonesFate {
    /// The clone and its origin snapshot are destroyed.
    Destroyed,
    /// The clone stands,
    /// unmounted,
    /// for the commit service.
    SetAside,
}

/// What:
///  Release the managed lock and run Git's own checkout in the kept slot.
/// Why:
///  The fallback's next step needs the registration,
///  so the lock goes but the registration and slot folder stay;
///  the checkout runs only against the association this add's record and pointer prove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = await releaseAndCheckoutWithGit(steps, record, fate);
/// ```
pub(super) fn release_and_checkout_with_git(
    steps: &Steps<'_>,
    record: &BindingRecord,
    fate: TheClonesFate,
) -> Result<Vec<String>, StepRefusal> {
    let mut lines: Vec<String> = Vec::new();
    let home_path: PathBuf = home_folder(steps.route.common_dir.as_path());
    let facts = match read_the_recorded_facts(
        steps.route.common_dir.as_path(),
        steps.route.slot.as_str(),
    ) {
        Ok(facts) => facts,
        Err(refusal) => {
            return Err(StepRefusal::refused(format!(
                "the lock's facts cannot be read ({})",
                refusal.words(steps.route.slot.as_str(), home_path.as_path())
            )));
        }
    };
    let Some(registration_path) = record.registration_path() else {
        return Err(StepRefusal::refused(String::from(
            "the record names no registration, so the managed lock cannot be released",
        )));
    };
    let registration: std::fs::File = match std::fs::File::open(registration_path.as_path()) {
        Ok(registration) => registration,
        Err(error) => {
            return Err(StepRefusal::refused(format!(
                "the registration {} cannot be opened ({error})",
                registration_path.display()
            )));
        }
    };
    match write_the_lost_lock(
        registration_path.as_path(),
        steps.route.slot.as_str(),
        &facts.nonce,
    ) {
        InstallAnswer::Wrote {
            line,
        } => lines.push(format!("monochromatic-git-policy-cli: {line}\n")),
        InstallAnswer::ALockStands => {}
        InstallAnswer::Refused {
            reason,
        } => {
            return Err(StepRefusal::refused(format!(
                "the managed lock could not be written again before its release ({reason})"
            )));
        }
    }
    // `match` takes the two variants apart: a destroyed clone is proved gone, a clone set aside still stands.
    let proof: CloneDestructionProof = match fate {
        TheClonesFate::Destroyed => match prove_the_recorded_clone_is_gone(
            steps.route.slot.as_str(),
            &facts.clone,
            &TheLiveCloneAnswer::Absent,
        ) {
            Ok(proof) => proof,
            Err(refusal) => return Err(StepRefusal::refused(refusal.words())),
        },
        TheClonesFate::SetAside => {
            let Some(guid) = facts.clone.guid else {
                return Err(StepRefusal::refused(String::from(
                    "the record names no clone GUID, so the managed lock cannot be released for the clone set aside",
                )));
            };
            CloneDestructionProof::a_clone_set_aside(
                steps.route.slot.as_str(),
                facts.clone.dataset.as_str(),
                guid,
            )
        }
    };
    let released = match release_the_managed_lock(
        &registration,
        registration_path.as_path(),
        steps.route.slot.as_str(),
        &facts,
        &proof,
    ) {
        Ok(released) => released,
        Err(refusal) => return Err(StepRefusal::refused(refusal.words())),
    };
    let _registration: &Path = released.registration.as_path();
    if let Some(recorded) = record.slot_identity {
        let live: FolderIdentity =
            match FolderIdentity::of_folder(steps.route.destination.as_path()) {
                Ok(live) => live,
                Err(error) => {
                    return Err(StepRefusal::refused(format!(
                        "the slot {} cannot be identified ({error})",
                        steps.route.destination.display()
                    )));
                }
            };
        if live != recorded {
            return Err(StepRefusal::refused(format!(
                "the slot {} is another folder than the one the registration was made in, so Git's own checkout did not run",
                steps.route.destination.display()
            )));
        }
    }
    let bound = bind_registration(
        steps.route.common_dir.as_path(),
        steps.route.destination.as_path(),
    )
    .map_err(StepRefusal::refused)?;
    let mut runner: RouteGit<'_> = RouteGit {
        real_git: steps.real_git,
        overlay: steps.overlay,
    };
    let status = checkout_like_git_with((steps.plan, &bound, &mut runner), None, steps.quiet);
    if !status.succeeded() {
        let ended: String = match status.code {
            Some(code) => code.to_string(),
            None => String::from("signal"),
        };
        return Err(StepRefusal::refused(format!(
            "Git's own checkout in {} did not succeed (status {ended})",
            steps.route.destination.display()
        )));
    }
    return Ok(lines);
}

/// What:
///  Leave an attempted clone and its origin snapshot to the commit service
///  and finish the worktree with Git's own checkout when the root half never answered
///  and its mount could not be proved gone.
/// Why:
///  Nothing of the clone or snapshot is destroyed while a late mount may still come;
///  the clone is set aside with its records for the service,
///  and the worktree is still there.
///
/// # Errors
/// The clone cannot be set aside or unmounted,
/// or Git's own checkout refused.
pub(crate) fn finish_with_gits_own_checkout_leaving_the_clone(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<Vec<String>, StepRefusal> {
    match set_the_refused_clone_aside(steps, record)? {
        AsideEnd::SetAside => {}
        AsideEnd::Held => {
            return Err(StepRefusal::refused(String::from(
                "the attempted clone is held in another mount namespace and cannot be set aside for the commit service yet",
            )));
        }
        AsideEnd::NoCloneStands => {
            return Err(StepRefusal::refused(String::from(
                "the attempted clone no longer stands, so no worktree can be made from its slot",
            )));
        }
    }
    let lines: Vec<String> = release_and_checkout_with_git(steps, record, TheClonesFate::SetAside)?;
    remove_the_adds_records(steps)?;
    return Ok(lines);
}

/// Remove every record the add left,
/// the marker and capture before the settle marker and the binding last.
pub(super) fn remove_the_adds_records(steps: &Steps<'_>) -> Result<(), StepRefusal> {
    remove_a_record(
        steps.home_path,
        marker_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_a_record(
        steps.home_path,
        capture_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_a_record(
        steps.home_path,
        clone_written_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_settle_marker(steps.home_path, steps.route.slot.as_str())
        .map_err(StepRefusal::refused)?;
    remove_a_record(
        steps.home_path,
        origin_inventory_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_a_record(
        steps.home_path,
        clone_inventory_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_a_record(
        steps.home_path,
        binding_name(steps.route.slot.as_str()).as_str(),
    )?;
    crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_kept_list::remove_lists_for_slot(steps.home_path, steps.route.slot.as_str());
    return Ok(());
}

/// What:
///  How the proof-refusal fallback ended.
/// Why:
///  Git's own checkout outside the clone leaves lines a person reads after the claim is released,
///  while a clone another mount namespace held becomes the filled worktree the route finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FallbackEnd = { kind: 'fell-back'; lines: string[] } | { kind: 'filled'; trash?: PendingTrash };
/// ```
pub(crate) enum FallbackEnd {
    /// The clone and snapshot were destroyed and Git's own checkout made the worktree.
    FellBack(Vec<String>),
    /// The clone could not be put away and now stands as the filled worktree.
    Filled(Option<PendingTrash>),
}

/// What:
///  Destroy what this add made and finish the worktree with Git's own checkout at the same slot,
///  naming the route that made it and why the clone was abandoned.
/// Why:
///  The bound is spent or the settle was resumed after a kill;
///  the binding stays until the checkout succeeds,
///  so a failed step leaves a state the next add at the same name can continue.
///
/// # Errors
/// A step of the settle or Git's own checkout refused,
/// with the advice that names the next add at the same slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = await finishWithGitsOwnCheckout(steps, record, reason);
/// ```
pub(crate) fn finish_with_gits_own_checkout(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
    reason: &str,
) -> Result<FallbackEnd, StepRefusal> {
    if record.phase != Phase::Settling || record.settle_reason != Some(SettleReason::Proof) {
        record.phase = Phase::Settling;
        record.settle_reason = Some(SettleReason::Proof);
        write_the_record(steps, record)?;
    }
    let started = begin_step("zfsProofFallback");
    fn run_the_fallback(
        steps: &Steps<'_>,
        record: &mut BindingRecord,
        reason: &str,
    ) -> Result<FallbackEnd, StepRefusal> {
        // What: whether this add's clone already stands in the set-aside folder for the commit service.
        // Why:  the clone was unmounted and its records copied there before this command began,
        //  so the slot is a half-filled checkout now and must not be asked to set the clone aside again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isAGivenUpClone(commonDir, record.cloneDataset)) return finishBesideTheSetAsideClone(steps, record);
        // ```
        let already_set_aside: bool = is_a_given_up_clone(
            steps.route.common_dir.as_path(),
            record.clone_dataset.as_str(),
        );
        if already_set_aside {
            // `?` stops the fallback when the checkout or a record removal refuses.
            let lines: Vec<String> =
                release_and_checkout_with_git(steps, record, TheClonesFate::SetAside)?;
            remove_the_adds_records(steps)?;
            // `FallbackEnd::FellBack` wraps the lines the person reads after the claim is released.
            return Ok(FallbackEnd::FellBack(lines));
        }
        let held_clone: bool = a_verified_mounted_clone_is_held(steps, record)?;
        let tree: Option<String> = settle_marker_tree(
            steps,
            record,
            SettleNext::Fallback,
            PROOF_ATTEMPT_BOUND,
            reason,
        )?;
        if held_clone {
            let trash: Option<PendingTrash> = keep_the_clone_and_finish_the_worktree(
                steps,
                record,
                reason,
                PROOF_ATTEMPT_BOUND,
                tree.as_deref(),
            )?;
            return Ok(FallbackEnd::Filled(trash));
        }
        // Nobody waits for a look at every entry: a clone the pool cannot show untouched at once is set aside.
        let made: AsItWasMade = unmount_the_added_clone_if_nobody_wrote_into_it(steps, record)?;
        // `mut` lets the two answers below change.
        let mut held: bool = made == AsItWasMade::Held;
        // The written space a later ask for the destroy compares with.
        let written_before_the_last_proof: Option<u64> = made.written_before_the_last_proof();
        // Whether the clone was set aside.
        let mut set_aside: bool = false;
        if made == AsItWasMade::ProveIt {
            // `match` takes the three ends apart.
            match set_the_refused_clone_aside(steps, record)? {
                AsideEnd::SetAside => set_aside = true,
                AsideEnd::Held => held = true,
                // Nothing stands to set aside, and the destroy below finds nothing either.
                AsideEnd::NoCloneStands => {}
            }
        }
        if held {
            let trash: Option<PendingTrash> = keep_the_clone_and_finish_the_worktree(
                steps,
                record,
                reason,
                PROOF_ATTEMPT_BOUND,
                tree.as_deref(),
            )?;
            return Ok(FallbackEnd::Filled(trash));
        }
        // What became of the clone decides how the managed lock is released.
        let fate: TheClonesFate = if set_aside {
            TheClonesFate::SetAside
        } else {
            // A copy the pool keeps calling busy stays, and the fill mounts it again and makes the worktree of it.
            let destroyed: TheRecordedClone =
                destroy_the_added_objects(steps, record, written_before_the_last_proof)?;
            if destroyed == TheRecordedClone::StillBusy {
                let trash: Option<PendingTrash> = keep_the_clone_and_finish_the_worktree(
                    steps,
                    record,
                    reason,
                    PROOF_ATTEMPT_BOUND,
                    tree.as_deref(),
                )?;
                return Ok(FallbackEnd::Filled(trash));
            }
            TheClonesFate::Destroyed
        };
        let lines: Vec<String> = release_and_checkout_with_git(steps, record, fate)?;
        remove_the_adds_records(steps)?;
        return Ok(FallbackEnd::FellBack(lines));
    }
    let result: Result<FallbackEnd, StepRefusal> =
        end_step_with(started, run_the_fallback(steps, record, reason));
    return match result {
        Ok(FallbackEnd::FellBack(mut lines)) => {
            lines.push(fallback_route_line(
                steps.route.slot.as_str(),
                PROOF_ATTEMPT_BOUND,
                reason,
            ));
            Ok(FallbackEnd::FellBack(lines))
        }
        Ok(FallbackEnd::Filled(trash)) => Ok(FallbackEnd::Filled(trash)),
        Err(failure) => {
            let code: i32 = match failure.code == 0 {
                true => REFUSED_EXIT_CODE,
                false => failure.code,
            };
            Err(StepRefusal {
                message: fallback_failed_line(steps.route.slot.as_str(), failure.message.as_str()),
                code,
                proof: false,
            })
        }
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_fallback_tests.rs"]
mod tests;
