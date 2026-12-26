//! What:
//!  The removal of every wrapper-made worktree whose branch a merge just landed on the branch it ran in.
//! Why:
//!  On btrfs each worktree the wrapper adds is a snapshot,
//!  and a snapshot keeps every file of the worktree it was taken from as it was at the add,
//!  ignored build output included,
//!  until the snapshot itself goes.
//!  A finished worktree that nobody removes therefore pins a generation of that tree's files,
//!  and the space shows up nowhere until all of them are gone.
//!  Nothing removed them:
//!  `git worktree remove` was the only route,
//!  and a person had to run it.
//!  The event that ends a worktree's use is its branch landing,
//!  and the merge that lands the branch sees it,
//!  so this runs after that merge and answers with what it removed and what it left.
//!  A worktree is removed only when all of these hold:
//!  the wrapper recorded that it made it (`worktree_added_by_the_wrapper.rs`),
//!  the branch it has checked out holds a commit of its own,
//!  it is not the worktree the command runs in,
//!  it is not locked,
//!  no merge,
//!  rebase,
//!  cherry-pick,
//!  revert or bisect is in progress,
//!  no process works inside it,
//!  every ignored file of it is also in the worktree the merge ran in,
//!  and Git removes it without `--force`.
//!  The ignored files are the one hole Git leaves:
//! `git worktree remove` deletes what Git ignores without a word,
//! and the btrfs destroy takes the whole directory,
//!  so a file the person wrote there after the add would go with it.
//!  The source is the proof available (`worktree_landed_ignored_files.rs`):
//!  an ignored file this repository's worktree holds with the same kind,
//! mode and bytes is state the repository already has,
//!  and one it does not hold that way may be the person's,
//! so the worktree stays and the file is named.
//!  A branch that has never moved since it was made holds no commit of its own,
//!  and no merge brought any of its work in:
//!  a merge that brings in another branch's commits brings every branch sitting on those commits along in the same set,
//!  so `git merge main` inside a feature worktree removed a worktree a person had just added
//!  (a cross-vendor audit of `574063773d`,
//! finding F4).
//!  The oldest entry of the branch's own reflog names the commit it was made at,
//!  and a branch whose tip is that commit has no commit of its own;
//!  a repository that keeps no reflog for it proves nothing,
//!  and the branch stays a candidate as it did before
//!  (`worktree_branch_reflog.rs`).
//!  A branch that has moved holds no commit of its own either when another branch's own reflog names the commit it holds:
//!  its own reflog records a move there from another commit,
//!  while a branch created at a commit records no commit as the value before it and proves nothing.
//!  A person who runs `git reset --hard main` in a task worktree moves its branch onto main's commit and makes nothing,
//!  and the tip differs from the commit the branch was made at,
//!  so movement alone read it as the branch's own work and the merge that brought main in took the worktree
//!  (a cross-vendor review of the landed sweep,
//!  round 208).
//!  The branch whose reflog is asked need not still sit on that commit:
//!  one that committed again names the same commit in an older line,
//!  and a rule that demanded the tip equal the candidate's found no witness and took the worktree anyway.
//!  The one move this merge wrote in the branch it ran in is no witness,
//!  because a fast-forward records exactly that line and it would otherwise read as another branch's work.
//!  A branch moved onto a commit this one made is the mirror of that and keeps the worktree,
//!  since Git records no owner of a commit,
//!  and a landed worktree whose tip another branch's history passed through stays the same way:
//!  a worktree this rule cannot prove it may remove stays.
//!  Ignored directories are the build state this sweep exists to give back and go with the worktree.
//!  The process the sweep runs in counts as one working in a worktree:
//!  `-C` names the repository a command works on,
//!  never its own working folder,
//!  so excluding the worktree the command runs in by its path did not cover
//!  a wrapper a program started in a landed one,
//!  and the sweep removed the folder that program had set the command loose in
//!  (a cross-vendor audit of the landed sweep).
//!  The worktree then stays,
//! the notice says this command was started in it,
//!  and a person removes it when nothing there is theirs.
//!  What is left is Git's own decision in Git's own words:
//!  the removal runs real `git worktree remove` unless the btrfs destroy applies,
//!  so a worktree holding a modified or untracked file is refused by Git exactly as it is for a person,
//!  and what the person reads here is Git's sentence.
//!  Everything else is named with its reason and left alone.
//!  What the removal deletes beside the files Git keeps is read again inside the removal,
//!  after its proof of cleanliness and immediately before the destroy:
//!  a worktree a command added inside the candidate while the sweep ran is in the registrations only after that command
//!  finishes,
//!  so the list the sweep read at its start proves nothing about it,
//!  and the removal took the nested worktree's changed files and its own record with the parent
//!  (a cross-vendor review of the landed sweep,
//!  round 208);
//!  a push failure recorded in the candidate's own Git directory after the one removal snapshot the sweep takes went
//!  with that directory,
//!  so the snapshot is retaken there too,
//!  and a worktree whose records could not all be copied stays and says where they are;
//!  what no look can keep is an add or a record that arrives between that last look and the destroy,
//!  which is the window `worktree_remove.rs` takes for every write and lock in the tree it deletes.
//!  A commit a reference lock holds in a landed worktree lives in that worktree's own Git directory
//!  and on its per-worktree reference,
//! and both go with the removal,
//!  so every held commit reaches `refs/cli-git/kept/<batch>` of the common Git directory before a candidate is examined
//!  (`worktree_removal_held_commits.rs`),
//!  and the person reads where the commit is before reading that the worktree went.
//!  A removal that the fast destroy cannot take is handed to the commit service instead of run here:
//!  removing a worktree Git removes file by file reads every tracked file of it and can take minutes,
//!  and it is a step that may not be run twice,
//!  so a merge that ran it kept the person's command open for as long as the deletion took
//!  (the coordinator's integration passes on 2026-11-11 waited more than twenty seconds on one,
//!  `still waiting for git worktree remove ..., a bulk step ..., it is a step that may not be run twice`).
//!  The record that names the removal outlives the command,
//!  the repository's commit service performs it,
//!  and Git's own words for a refusal settle there as the record's outcome.
//!  Everything proved here is proved again by that service immediately before it destroys anything
//!  (`worktree_removal_second_look.rs`),
//!  because this proof is spent when the record is written and the destruction happens later:
//!  a worktree added inside the candidate,
//!  an ignored file written in it,
//!  a push failure its own Git directory records,
//!  a process that starts working in it and a commit a reference lock then holds are all read there again,
//!  and a worktree that no longer meets a condition stays and is named in the repository's kept-worktree notices.
//!  Nothing here can fail the merge that woke it.
//!  The sweep is split across siblings because this file is over the line limit:
//!  this one decides which candidates this merge landed and walks them,
//!  `worktree_landed_removal_records.rs` holds what it is asked with and answers with,
//!  `worktree_landed_removal_landed_branches.rs` decides which branches landed,
//!  `worktree_landed_removal_one_candidate.rs` examines and removes one of them,
//!  `worktree_landed_removal_examined_outcome.rs` puts what one examination came to into the sweep,
//!  and `worktree_landed_removal_remembered_worktrees.rs` examines the kept worktrees a later sweep remembers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sweep = sweepLandedWorktrees({ context, commonDir, currentRoot, procRoot }, before, now, branch);
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::landed_sweep_progress::{
    looked_at_worktrees,
    mark_worktree_looked_at,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::{
    RegisteredWorktree,
    registered_worktrees,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_landed_branches::{
    candidates_landed_by_merge,
    tip_of_branch,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_others_still_build_on::{
    a_branch_builds_on_tip,
    finished_branches,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_one_candidate::{
    Examined,
    examine_and_remove,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::KeptWorktree;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::LandedPlace;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::LandedSweep;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::LandedSweepControl;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::LandedSweepProgress;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::TellTheServiceOnce;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::RememberedKept;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_which_was_made_from_which::Lineage;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::{
    remember_kept,
    remembered_kept,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_examined_outcome::{
    OutcomeOfOne,
    record_examined,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_remembered_worktrees::retry_remembered;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::{
    LandedCandidate,
    LandedSweepRecord,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::identity_standing_there;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_commits::{
    KeptCommits,
    keep_held_commits,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_rescue::snapshot_linked_worktrees;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_operations::LinuxOperations;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_where_it_landed::{
    MainHolds,
    an_earlier_landing_stands,
    main_holds,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_checkout_of_a_branch::checkout_of_branch;
use std::collections::{
    HashMap,
    HashSet,
};
use std::path::PathBuf;

/// What:
///  The worktrees whose branch this merge landed,
///  removed when every condition holds and left with their reason otherwise.
/// Why:
///   The event that ends a worktree's use is its branch landing,
///  so the set is the branches contained in the new head and not those already contained in the head before the merge:
///  a branch that merely sat on an older commit of the landed branch is not work this merge brought in,
///  and neither is one that has never moved since it was made:
///  the commits it points at came from another branch,
///  which the merge brought in on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sweepLandedWorktrees(place, before, now, landedBranch)
/// ```
pub fn sweep_landed_worktrees(
    place: &LandedPlace<'_>,
    before: &str,
    now: &str,
    landed_branch: &str,
) -> LandedSweep {
    let mut sweep: LandedSweep = LandedSweep {
        landed_branch: String::from(landed_branch),
        ..LandedSweep::default()
    };
    // What: one reader remembers each branch's reflog for the whole sweep.
    // Why:  the candidates and the walk of their worktrees ask about the same branches.
    let lineage: Lineage<'_> = Lineage::read(place.context, place.common_dir);
    let landed: Vec<LandedCandidate> = match candidates_landed_by_merge(
        place.context,
        place.cwd,
        place.common_dir,
        before,
        now,
        landed_branch,
        &lineage,
    ) {
        Ok(found) => {
            let mut landed: Vec<LandedCandidate> = Vec::new();
            for one in found.into_iter() {
                landed.push(LandedCandidate {
                    reference: one.reference,
                    tip: one.tip,
                });
            }
            landed
        }
        Err(reason) => {
            sweep.failed = Some(reason);
            return sweep;
        }
    };
    return sweep_selected(
        place,
        &landed,
        sweep,
        &lineage,
        &LandedSweepControl::none(),
        None,
        Some(now),
    );
}

/// What:
///  Sweep the worktrees of the candidate branches a merge recorded.
/// Why:
///   The merge has already chosen the branches it landed and the tips they held then,
///  and the service reads those from the durable record when it runs.
///  A branch whose tip is another commit now keeps its worktree,
///  because somebody began to work in it again between the merge and this examination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sweep = sweepLandedWorktreesForRecord(place, record);
/// ```
pub(crate) fn sweep_landed_worktrees_for_record(
    place: &LandedPlace<'_>,
    record: &LandedSweepRecord,
    control: &LandedSweepControl,
    sweep_id: Option<&str>,
) -> LandedSweep {
    let sweep: LandedSweep = LandedSweep {
        landed_branch: record.landed_branch.clone(),
        ..LandedSweep::default()
    };
    // What: keep only the candidates whose work the recorded branch received.
    // Why:  a record an earlier release wrote can list a base that was only brought into a branch made from it
    //       (issue 7271).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const candidates = record.candidates.filter((one) => lineage.landed(one.reference, receiving));
    // ```
    let lineage: Lineage<'_> = Lineage::read(place.context, place.common_dir);
    let receiving: String = format!("refs/heads/{}", record.landed_branch);
    let mut candidates: Vec<LandedCandidate> = Vec::new();
    for one in &record.candidates {
        if lineage.landed(one.reference.as_str(), receiving.as_str()) {
            candidates.push(one.clone());
        }
    }
    return sweep_selected(
        place,
        &candidates,
        sweep,
        &lineage,
        control,
        sweep_id,
        Some(record.after.as_str()),
    );
}

/// What:
///  Walk the registered worktrees of one candidate set and examine each one.
/// Why:
///  Both the immediate and the recorded sweep need the landed tip.
///  One lookup checks membership and supplies the tip a later retry must still find.
fn sweep_selected(
    place: &LandedPlace<'_>,
    candidates: &[LandedCandidate],
    mut sweep: LandedSweep,
    lineage: &Lineage<'_>,
    control: &LandedSweepControl,
    sweep_id: Option<&str>,
    landing_commit: Option<&str>,
) -> LandedSweep {
    if candidates.is_empty() {
        return sweep;
    }
    let already_looked: HashSet<PathBuf> = match sweep_id {
        Some(id) => looked_at_worktrees(place.common_dir, id)
            .into_iter()
            .collect(),
        None => HashSet::new(),
    };
    // A held commit lives on the worktree's own reference and in its own Git directory, and both go with the removal, so
    // every one of them reaches a reference of this repository first: the ordinary `git worktree remove` keeps them the same
    // way (`worktree_removal_held_commits.rs`). Nothing here can fail the merge, so the lines are kept for the notice.
    // A held commit that no reference could keep lives only in the worktree a removal would delete, so then nothing is
    // removed: the refusal's paragraphs say which commit and what to do, and the sweep reports them as its reason.
    let kept: KeptCommits = keep_held_commits(place.common_dir, place.context);
    sweep.kept_commits = kept.said;
    if !kept.refused.is_empty() {
        sweep.refused_commits = true;
        sweep.failed = Some(kept.refused.join("\n"));
        return sweep;
    }
    // The unshown push failures and unfinished pushes of every linked worktree live in its own Git directory, which the
    // removal deletes, so they are copied into the removal snapshot first, exactly as the person's `git worktree remove`
    // path does (`snapshot_before_worktree_removal`): the sweep runs no such command, and without this its removals
    // destroyed those records with no word to anyone (a cross-vendor audit of `574063773d`, finding F3).
    sweep.rescue_problems = snapshot_linked_worktrees(place.common_dir);
    // What:     `extend` appends every element of the answer to the list.
    // Why:      a leftover registration keeps nothing here, so this is where it is named, once.
    sweep
        .rescue_problems
        .extend(crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::leftover_registrations_said_once(
            place.common_dir,
        ));
    let registered: Vec<RegisteredWorktree> = match registered_worktrees(place.common_dir) {
        Ok(found) => found,
        Err(reason) => {
            sweep.failed = Some(reason);
            return sweep;
        }
    };
    // A service that does not answer costs this merge one wait and not one per candidate: the record is what outlives
    // the command, and every later command of the repository wakes the same service
    // (`HAND_OVER_GREETING_WAIT`, `wait_ceilings.rs`). A branch named for a merge that never waits on a removal had the
    // merge wait about two seconds for each of four candidates against a stopped service
    // (an audit of the release changeover, finding 7).
    // What: the records earlier sweeps left are read before this sweep writes any of its own.
    // Why:  a worktree kept a moment ago by this same sweep must not be examined a second time by the retry pass below.
    let earlier_kept: Vec<RememberedKept> = remembered_kept(place.common_dir);
    let wake_failed: std::cell::RefCell<Option<String>> = std::cell::RefCell::new(None);
    let told = TellTheServiceOnce {
        wake_failed: &wake_failed,
        place,
    };
    let mut tips: HashMap<&str, &str> = HashMap::new();
    for candidate in candidates {
        tips.insert(candidate.reference.as_str(), candidate.tip.as_str());
    }
    let sweep_destination: String = sweep.landed_branch.clone();
    // What: `match` takes the reading or its failure; a failure ends the sweep with its words.
    // Why:  where the work landed is what the ignored files are compared with, so a guess is not taken for it.
    let on_main: MainHolds = match main_holds(place.context, place.common_dir, lineage) {
        Ok(found) => found,
        Err(reason) => {
            sweep.failed = Some(reason);
            return sweep;
        }
    };
    let finished: HashSet<String> = match finished_branches(
        place.context,
        place.cwd,
        lineage,
        sweep.landed_branch.as_str(),
    ) {
        Ok(found) => found,
        Err(reason) => {
            sweep.failed = Some(reason);
            return sweep;
        }
    };
    let mut examined_this_sweep: HashSet<PathBuf> = HashSet::new();
    for one in &registered {
        if control.stop_if_requested(&mut sweep) {
            return sweep;
        }
        if already_looked.contains(&one.admin) {
            continue;
        }
        // Nothing can land on a branch a worktree does not have, so a registration on a detached `HEAD` is no candidate.
        // It stays in the list the nested-worktree question reads, because a worktree on a detached `HEAD` holds files that
        // exist nowhere else (issue 6428's finding 3).
        let Some(branch) = one.branch.clone() else {
            continue;
        };
        let Some(&tip) = tips.get(branch.as_str()) else {
            continue;
        };
        if place.current_root == Some(one.worktree.as_path()) {
            continue;
        }
        // A registration that was not there when the merge started belongs to work that began after it, so this merge is
        // not the event that ended it, and it is not examined at all.
        if !place.registered_before.holds(one.admin.as_path()) {
            continue;
        }
        // What: `let destination` is the main branch's name when that branch holds the tip.
        // Why:  work that stands on the main branch landed there, whichever merge is looking (issue 7273).
        let on_main_branch: Option<&str> = on_main.destination_of(branch.as_str(), tip);
        // Another working branch that contains this tip is still built on, so its worktree stays and the reason names it.
        match a_branch_builds_on_tip(
            place.context,
            place.cwd,
            lineage,
            branch.as_str(),
            tip,
            sweep.landed_branch.as_str(),
            &finished,
            landing_commit,
        ) {
            Ok(Some(builder)) => {
                let why: String = format!(
                    "the branch {builder} contains its tip and is still built on, so the worktree stays"
                );
                // What: the record a later sweep retries, so the worktree is looked at once that branch lands or goes.
                // Why:  a kept worktree without a record is never a candidate again and would hold its snapshot for ever.
                let destination: String = on_main_branch
                    .unwrap_or(sweep_destination.as_str())
                    .to_owned();
                if destination != sweep_destination {
                    sweep
                        .landed_earlier_on
                        .insert(one.worktree.clone(), destination.clone());
                }
                let identity: Result<String, String> =
                    identity_standing_there(&one.worktree, &one.admin);
                let record_problem: Option<String> = match identity {
                    Ok(standing) => {
                        let checkout: Option<PathBuf> = checkout_of_branch(
                            place.context,
                            place.common_dir,
                            destination.as_str(),
                            one.worktree.as_path(),
                        )
                        .ok()
                        .flatten();
                        let remembered: RememberedKept = RememberedKept {
                            worktree: one.worktree.clone(),
                            registration: one.admin.clone(),
                            identity: standing,
                            branch: branch.clone(),
                            destination,
                            tip: tip.to_owned(),
                            landed_commit: landing_commit.map(str::to_owned),
                            source_root: checkout,
                        };
                        remember_kept(place.common_dir, &remembered).err()
                    }
                    Err(reason) => Some(reason),
                };
                let why: String = match record_problem {
                    None => why,
                    Some(reason) => {
                        format!("{why}; no retry record was written ({reason})")
                    }
                };
                sweep.kept.push(KeptWorktree {
                    worktree: one.worktree.clone(),
                    branch,
                    why,
                });
                continue;
            }
            Ok(None) => {}
            Err(reason) => {
                sweep.failed = Some(reason);
                return sweep;
            }
        }
        // What: `is_none` and `if let Ok(..)`: only off the main branch is an earlier record asked, with the identity
        //       of the two folders standing now.
        // Why:  a worktree an earlier sweep kept is examined by the retry below, against the branch it landed on then.
        if on_main_branch.is_none()
            && let Ok(standing) = identity_standing_there(&one.worktree, &one.admin)
            && an_earlier_landing_stands(
                place.context,
                place.common_dir,
                lineage,
                earlier_kept.as_slice(),
                one,
                standing.as_str(),
                branch.as_str(),
                tip,
            )
        {
            continue;
        }
        if let Some(id) = sweep_id
            && let Err(reason) = mark_worktree_looked_at(place.common_dir, id, one.admin.as_path())
        {
            sweep.failed = Some(reason);
            return sweep;
        }
        control.before_worktree(one.worktree.as_path());
        // A branch whose tip moved after the merge landed it has work that began after that merge,
        // so the worktree stays with that reason: the service runs later than the merge and the person may have returned to it.
        examined_this_sweep.insert(one.worktree.clone());
        let current: Option<String> =
            tip_of_branch(place.context, place.common_dir, branch.as_str());
        if current.as_deref() != Some(tip) {
            sweep.kept.push(KeptWorktree {
                worktree: one.worktree.clone(),
                branch: branch.clone(),
                why: format!(
                    "the branch {branch} moved after this merge landed it, so somebody began to work there again"
                ),
            });
            continue;
        }
        let identity = match identity_standing_there(&one.worktree, &one.admin) {
            Ok(identity) => identity,
            Err(why) => {
                sweep.kept.push(KeptWorktree {
                    worktree: one.worktree.clone(),
                    branch,
                    why,
                });
                continue;
            }
        };
        // What: `unwrap_or` takes the main branch's name or, without one, the merge's own branch; `to_owned` copies it.
        // Why:  this is the branch whose checkout the ignored files are compared with.
        let destination: String = on_main_branch
            .unwrap_or(sweep_destination.as_str())
            .to_owned();
        if destination != sweep_destination {
            sweep
                .landed_earlier_on
                .insert(one.worktree.clone(), destination.clone());
        }
        // What: `.ok().flatten()` turns a failure or an absent checkout into nothing.
        // Why:  an earlier release reads this folder from a retry record, and the examination finds it afresh.
        let checkout: Option<PathBuf> = checkout_of_branch(
            place.context,
            place.common_dir,
            destination.as_str(),
            one.worktree.as_path(),
        )
        .ok()
        .flatten();
        let candidate = RememberedKept {
            worktree: one.worktree.clone(),
            registration: one.admin.clone(),
            identity,
            branch: branch.clone(),
            destination,
            tip: tip.to_owned(),
            landed_commit: landing_commit.map(str::to_owned),
            source_root: checkout,
        };
        let examined: Examined = examine_and_remove(
            place,
            &told,
            one,
            registered.as_slice(),
            &LinuxOperations,
            Some(&candidate),
        );
        record_examined(
            place,
            one,
            OutcomeOfOne {
                branch: branch.as_str(),
                examined,
            },
            &mut sweep,
        );
    }
    if control.stop_if_requested(&mut sweep) {
        return sweep;
    }
    // A worktree an earlier sweep kept is examined again by this later sweep,
    // with every guard the sweep uses now, and only after its original identity and landed tip still hold.
    let progress: LandedSweepProgress<'_> = LandedSweepProgress {
        control,
        already_looked: &already_looked,
        sweep_id,
    };
    retry_remembered(
        place,
        &told,
        earlier_kept.as_slice(),
        registered.as_slice(),
        &examined_this_sweep,
        lineage,
        &mut sweep,
        &progress,
    );
    return sweep;
}

/// The controls of the sweep stay out of the release executable.
#[cfg(test)]
#[path = "worktree_landed_removal_tests.rs"]
mod tests;
