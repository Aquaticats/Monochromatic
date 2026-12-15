//! What:
//!  The service's own removal of one worktree a command handed over,
//!  and the choice of which destroy a record asks for.
//! Why:
//!  `git worktree remove` is Git's line:
//!  it deletes what Git ignores and refuses what it would keep,
//!  so a tracked edit or an untracked file stops it and its sentence is what the person reads.
//!  Everything the sweep proved is proved again here,
//!  because the proof was spent when the record was written and this destruction happens later.
//!  The other kind of record names a subvolume a removal already renamed out of the way,
//!  and that one is the kernel's delete,
//!  so one place decides which of the two a record asks for.
//!  A tree that holds a subvolume or a mount point this program did not make is never given to Git,
//!  because Git's own removal deletes what is mounted at a mount point and unlinks the files of a nested worktree,
//!  so this removal answers the removal made around such a volume as one of its own endings
//! (`worktree_remove_hand_over_around_a_foreign_volume.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! deleteSubvolumeOfWith(given, item, procRoot): Verdict // Git's own removal, or the kernel's delete
//! removeTheWorktreeOf(given, item, procRoot): Verdict
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::{Creation, UNVERIFIED_CREATION, creation_for_removal};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_commits::{
    KeptCommits,
    keep_held_commits,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_second_look::{
    SecondLook,
    why_the_worktree_stays_and_the_programs_it_went_past,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_around_a_foreign_volume::remove_around_what_is_not_this_removals;`
//           imports the removal made around a volume this removal did not make.
// Why:      That answer needs the volume report and the record a person reads, which are
//           its own file's subject, and this file only decides to ask for it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { removeAroundWhatIsNotThisRemovals } from './worktree_remove_hand_over_around_a_foreign_volume';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_around_a_foreign_volume::remove_around_what_is_not_this_removals;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_begun_record::{
    begun_identity,
    forget_begun,
    record_begun,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_worktree_notice::keep_the_worktree;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::WORKTREE_REMOVAL_REFERENCE;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::{
    compared_with_of,
    identity_standing_there,
    why_this_is_another_worktree,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_git_and_pool::{
    the_pool_of,
    the_service_git,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_subvolume_delete::destroy_the_subvolume_of;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::{
    Registration,
    registered_worktree,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// Import the tag every log line of this subject carries.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_begun_record::TAG;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;

/// What:
///  The service's own delete of one handed-over record:
///  Git's own removal of a whole worktree read against `proc_root`,
///  or the kernel's destroy of the renamed subvolume the record names.
///  `given` is the Git setup the caller hands the removal of a whole worktree,
///  and `None` makes the removal resolve this process's own Git as the release does.
/// Why:
///  One kind of record carries both jobs,
///  and the field that names which it is is the reference,
///  so the choice is made once,
///  here,
///  and each destroy says what became of the record.
///  A whole-worktree removal reads the machine's processes to see whether anything works inside it,
///  which a control replaces with a table of its own
///  (issue 6475:
/// a container gate refused a removal over another test's process).
///  It also starts real Git,
///  and a control replaces the Git setup the same way,
///  so its work records what it learned under the fixture's cache place and never this account's
///  (issue 6571).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// deleteSubvolumeOfWith(given, item, procRoot): Verdict
/// ```
pub(crate) fn delete_subvolume_of_with(
    given: Option<&GitContext>,
    item: &WorkItem,
    proc_root: &Path,
) -> Verdict {
    // A record written for a whole worktree is Git's own removal, and one written for a renamed subvolume is the kernel's delete.
    if item.branch_ref == WORKTREE_REMOVAL_REFERENCE {
        return remove_the_worktree_of(given, item, proc_root);
    }
    return destroy_the_subvolume_of(item);
}

/// What:
///  The service's own removal of one landed worktree a command handed over,
///  with Git's own words as the verdict.
/// Why:
///  `git worktree remove` is Git's line:
///  it deletes what Git ignores and refuses what it would keep,
///  so a tracked edit or an untracked file stops it and its sentence is what the person reads.
///  A path that is gone is nothing to remove:
///  either another attempt removed the worktree,
///  or the person did.
///  A Git that cannot be found or started leaves the record to be tried again,
///  because nothing about the worktree was changed.
///  Everything the sweep proved is proved again here,
///  because the proof was spent when the record was written and this destruction happens later:
///  - the registration the record names is still the repository's registration of that path,
///    and its identity is the one the record was keyed by,
///    so a worktree a person added at the same path meanwhile is not this one and is left alone;
///  - the commit a reference lock holds in it reaches `refs/cli-git/kept/<batch>` of the common Git directory,
///    because the removal deletes the worktree's own reference and Git directory
///    (`worktree_removal_held_commits.rs`);
///  - the record that this program made the worktree is still beside the registration;
///  - and the rest of `worktree_removal_second_look.rs` holds:
///    no registered worktree inside it,
///    no lock,
///    no unfinished operation,
///    no process working in it,
///    read in the process table `proc_root` names,
///    no ignored file the worktree the proof was made from does not hold,
///    and every record of its own Git directory copied into a removal snapshot.
///
/// A worktree that stays is named in the repository's kept-worktree notices,
/// which the next command of any worktree shows,
/// so nothing is kept in silence.
/// A worktree whose registration cannot be read is named that way too,
/// with the reading that failed as its reason and no branch,
/// because the registration is what says which branch the worktree holds
/// (issue 6355).
/// A record that names no absolute path is the one that no notice names,
/// because no notice could name the worktree such a record means.
///
/// `proc_root` is the process table the holder scan reads:
/// the release hands in this machine's `/proc`,
/// and a control hands in one of its fixture's own,
/// so a control's verdict is not decided by the programs the machine runs beside it.
///
/// `given` is the Git setup this removal runs its children in,
/// and `None` resolves this process's own Git,
/// which is the one the release's removal starts today;
/// a control hands in the setup of its fixture,
/// whose overlay names the fixture's cache place and turns the system configuration off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeTheWorktreeOf(given, item, procRoot): Verdict
/// ```
pub(crate) fn remove_the_worktree_of(
    given: Option<&GitContext>,
    item: &WorkItem,
    proc_root: &Path,
) -> Verdict {
    let target: PathBuf = PathBuf::from(item.parent.as_str());
    if !target.is_absolute() {
        return Verdict::Failed(format!(
            "the record names no absolute path to remove: {}",
            item.parent
        ));
    }
    if !target.exists() {
        debug(
            TAG,
            format!("{} is gone already; nothing to remove", target.display()).as_str(),
        );
        forget_begun(item.git_dir.as_path(), item.id().as_str());
        return Verdict::Done;
    }
    // The instant this removal's record is claimed and nothing of the worktree has been read yet: a control that holds
    // this point measures the wait for a hand-over, never a proof of this removal's.
    // A release build reads neither stall variable (`service_fault.rs`).
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::stall(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::WORKTREE_REMOVAL_CLAIMED);
    let registration: Registration =
        match registered_worktree(item.git_dir.as_path(), target.as_path()) {
            Ok(found) => found,
            // A directory the repository does not register under that path is no worktree this record may remove, and Git
            // would refuse to remove it too. The directory stands, so the person reads why on their next command as they read
            // it for every other worktree this service keeps, and the registration that would say which branch it held is
            // the reading that failed.
            Err(reason) => {
                return keep_the_worktree(item, target.as_path(), None, reason.as_str(), &[]);
            }
        };
    // A path names whatever stands there when this service runs, so the worktree in front of this removal has to be the
    // one the proof was made for: the hand-over wrote that worktree's identity beside the registration, and a worktree a
    // person added at the same path since is another directory with another identity.
    if let Some(why) =
        why_this_is_another_worktree(item, target.as_path(), registration.admin.as_path())
    {
        debug(TAG, format!("{why}").as_str());
        return Verdict::Skipped(why);
    }
    // Read before Git deletes the worktree: the registration names the pool this worktree's shadow lives in, and a path
    //  that is gone names nothing.
    let pool: Option<(PathBuf, PathBuf)> = the_pool_of(target.as_path());
    let context: GitContext = match the_service_git(given, item) {
        Ok(found) => found,
        Err(reason) => return Verdict::Retry(reason),
    };
    // A commit a reference lock holds lives on the worktree's own reference and in its own Git directory, and the removal
    // deletes both. The sweep kept what was held when it ran; a batch that met a reference lock afterwards is held since.
    // A commit no reference can keep stops the removal, because nothing else would name it once the directory is gone.
    let kept: KeptCommits = keep_held_commits(item.git_dir.as_path(), &context);
    for line in &kept.said {
        log(format!("{line}").as_str());
    }
    if !kept.refused.is_empty() {
        return keep_the_worktree(
            item,
            target.as_path(),
            Some(registration.admin.as_path()),
            kept.refused.join("\n").as_str(),
            kept.said.as_slice(),
        );
    }
    let Some(creation) = creation_for_removal(&item.git_dir, &registration.admin, &target) else {
        return keep_the_worktree(
            item,
            target.as_path(),
            Some(registration.admin.as_path()),
            UNVERIFIED_CREATION,
            kept.said.as_slice(),
        );
    };
    if !creation.matches_request(&item.oid) {
        return Verdict::Skipped(String::from(
            "the queued removal belongs to a different worktree creation, so this registration stays",
        ));
    }
    let source: Option<PathBuf> = compared_with_of(registration.admin.as_path());
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: item.git_dir.as_path(),
        proc_root,
        source: source.as_deref(),
    };
    #[cfg(target_os = "linux")]
    if matches!(&creation, Creation::Clone(_)) {
        return match remove_the_queued_clone(&look, item, &target, &registration.admin, &creation) {
            Ok(()) => finished_removing(item, pool),
            Err(why) => {
                keep_the_worktree(item, &target, Some(&registration.admin), &why, &kept.said)
            }
        };
    }
    // A listed program whose working folder the kernel hides is gone past here as it is by the merge's own reading,
    // because this proof is what decides the removal the merge handed over: without it a locked screen would keep every
    // worktree a merge handed to this service (issue 6321).
    let mut past: Vec<String> = Vec::new();
    if let Some(why) = why_the_worktree_stays_and_the_programs_it_went_past(
        &look,
        target.as_path(),
        registration.admin.as_path(),
        &creation,
        &mut past,
    ) {
        return keep_the_worktree(
            item,
            target.as_path(),
            Some(registration.admin.as_path()),
            why.as_str(),
            kept.said.as_slice(),
        );
    }
    // The merge's own line named each of these already, and this record's outcome is what its reader looks at, so the
    // journal says it here too.
    for name in &past {
        log(format!(
            "the removal of {} went on past a listed program named {name}, whose working folder the kernel hides",
            target.display()
        ).as_str());
    }
    // A subvolume or mount point that is not this removal's is removed around on this route too, and for the same reason as on
    // the person's: Git's own removal would delete what is mounted at a mount point and unlink the files of a nested worktree,
    // and the proofs above were made before such a volume may have appeared. The volume and the directories that lead to it
    // stay, what is left is recorded for the person, and the same check decides it on both routes.
    if !crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume::volumes_below(
        target.as_path(),
    )
    .is_empty()
    {
        // The Git this attempt already resolved is the one that removal runs, so a second resolution never disagrees
        //  with the first about which Git removes the worktree.
        return remove_around_what_is_not_this_removals(
            &context,
            item,
            target.as_path(),
            &registration,
        );
    }
    // What Git is about to delete, and that the proofs held for it, is recorded first: a service killed in the middle of
    // the deletion leaves a tree Git refuses, and the next attempt finishes this program's own half-done work from here.
    let identity: String = identity_standing_there(target.as_path(), registration.admin.as_path());
    let begun: Option<String> = begun_identity(item.git_dir.as_path(), item.id().as_str());
    record_begun(
        item.git_dir.as_path(),
        item.id().as_str(),
        identity.as_str(),
    );
    let mut force: bool = false;
    if let Some(before) = begun {
        if before != identity {
            return keep_the_worktree(
                item,
                target.as_path(),
                Some(registration.admin.as_path()),
                "a removal of another worktree at this path began and was cut short, so nothing here is this record's to finish",
                kept.said.as_slice(),
            );
        }
        if !crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_only_deletions::only_deletions(
            &context,
            target.as_path(),
            registration.admin.as_path(),
        ) {
            return keep_the_worktree(
                item,
                target.as_path(),
                Some(registration.admin.as_path()),
                "a removal of this worktree began and a kill cut it short, and this worktree now holds a file Git would keep, so the removal is not finished over it",
                kept.said.as_slice(),
            );
        }
        force = true;
        debug(
            TAG,
            format!(
                "the removal of {} began and was cut short; it is finished now",
                target.display()
            )
            .as_str(),
        );
    }
    // The proof was made before this hand-over, and Git's own removal starts here: a commit on a detached `HEAD`, or a
    // file behind an `assume-unchanged` mark, made since that reading is Git work this destroy would delete, so the
    // question is asked once more in the moment the destroy is decided.
    if let Some(why) =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::git_work_it_would_destroy(
            &context,
            item.git_dir.as_path(),
            target.as_path(),
            registration.admin.as_path(),
        )
    {
        return keep_the_worktree(
            item,
            target.as_path(),
            Some(registration.admin.as_path()),
            why.as_str(),
            kept.said.as_slice(),
        );
    }
    let mut arguments: Vec<OsString> = vec![OsString::from("worktree"), OsString::from("remove")];
    if force {
        arguments.push(OsString::from("--force"));
    }
    arguments.push(target.clone().into_os_string());
    let output: GitOutput = match run_git(
        &context,
        &GitRequest::new(item.repository.as_path(), arguments.as_slice()),
    ) {
        Ok(finished) => finished,
        Err(error) => {
            return Verdict::Retry(format!(
                "Git could not be started to remove {} ({error})",
                target.display()
            ));
        }
    };
    if output.code != Some(0) {
        let words: String = String::from_utf8_lossy(output.stderr.as_slice())
            .trim()
            .to_owned();
        // Git kept it, and the merge that asked for the removal is over: the person reads why on their next command, not
        // only in this service's journal.
        return keep_the_worktree(
            item,
            target.as_path(),
            Some(registration.admin.as_path()),
            format!("Git refused to remove it: {words}").as_str(),
            kept.said.as_slice(),
        );
    }
    return finished_removing(item, pool);
}

/// Finish the work item only after its own removal path reports success.
fn finished_removing(
    item: &WorkItem,
    pool: Option<(PathBuf, PathBuf)>,
) -> Verdict {
    forget_begun(item.git_dir.as_path(), item.id().as_str());
    // A pool names the worktree it serves in every member's config and sits in the common Git directory, which Git's removal
    //  leaves alone, so the removal that just proved the worktree is gone takes it (`worktree_removal_clears_the_pool.rs`).
    if let Some((common, admin)) = pool {
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_clears_the_pool::clear_the_pool_of_a_removed_worktree(
            common.as_path(),
            admin.as_path(),
        );
    }
    return Verdict::Done;
}

/// What:
///  Run only the unforced, managed removal for a fresh clone the merge handed over.
/// Why:
///  Git's ordinary removal and the removal around a foreign volume have no clone identity proof.
///  A refusal here must end this attempt, even if the registration becomes a plain worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = removeAfterCheck(common, slot, noForce, () => checkStillSafe())
/// if (!result.finished) keep(result.reason)
/// ```
#[cfg(target_os = "linux")]
fn remove_the_queued_clone(
    look: &SecondLook<'_>,
    item: &WorkItem,
    target: &Path,
    admin: &Path,
    creation: &Creation,
) -> Result<(), String> {
    use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::{
        a_worktrees_cleanliness_sentence::a_worktrees_cleanliness_sentence,
        the_removals_cancelling,
    };
    use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::{
        TheLiveCleanliness, TheSlotToCheck, TheSlotsCleanliness,
    };
    use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume::volumes_below;
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::slot_of;
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::{
        proving_a_zfs_clone_may_be_removed::{
            removal_command_path::{REMOVED_EXIT_CODE, remove_after_check},
            removal_force::RemovalForce,
        },
        removing_a_clone_the_kernel_will_not_release::the_holders_a_force_ends::TheForcedArmThisBuildHas,
    };

    let common = look.common_dir;
    let slot = slot_of(target)?;
    let check = || {
        let mut past = Vec::new();
        if let Some(why) = why_the_worktree_stays_and_the_programs_it_went_past(
            look, target, admin, creation, &mut past,
        ) {
            return Err(why);
        }
        for name in past {
            log(&format!(
                "the removal of {} went on past a listed program named {name}, whose working folder the kernel hides",
                target.display()
            ));
        }
        if !volumes_below(target).is_empty() {
            return Err(String::from(
                "a separate volume stands inside the ZFS clone",
            ));
        }
        let cleanliness = TheLiveCleanliness {
            context: look.context,
        };
        cleanliness
            .the_slot_is_clean(&TheSlotToCheck {
                slot: target,
                registration: admin,
                common_dir: common,
            })
            .map_err(|refusal| return a_worktrees_cleanliness_sentence(&slot, &refusal))?;

        // What: read the identity again after the potentially long content check.
        // Why: the removal is allowed only for the registration, binding and lock the merge authorized.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (creationForRemoval(common, admin, target) !== expected) return refuse()
        // ```
        if registered_worktree(common, target)?.admin != admin
            || why_this_is_another_worktree(item, target, admin).is_some()
            || creation_for_removal(common, admin, target).as_ref() != Some(creation)
        {
            return Err(String::from(
                "the clone, registration or lock changed during the removal checks",
            ));
        }
        return Ok(());
    };
    let answer = remove_after_check(
        common,
        &slot,
        the_removals_cancelling(),
        RemovalForce::none(),
        &TheForcedArmThisBuildHas,
        &check,
    );
    if answer.code != REMOVED_EXIT_CODE
        || !matches!(target.try_exists(), Ok(false))
        || !matches!(admin.try_exists(), Ok(false))
    {
        return Err(answer.lines);
    }
    log(answer.lines.trim_end());
    return Ok(());
}
