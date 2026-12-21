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
//!  and `worktree_landed_removal_one_candidate.rs` examines and removes one of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sweep = sweepLandedWorktrees({ context, commonDir, currentRoot, procRoot }, before, now, branch);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::{
    RegisteredWorktree,
    registered_worktrees,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_landed_branches::{
    candidates_landed_by_merge,
    tip_of_branch,
};
#[cfg(test)]
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_landed_branches::holds_its_own_commits;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_one_candidate::{
    Examined,
    examine_and_remove,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::HandedOverWorktree;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::KeptWorktree;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::LandedPlace;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::LandedSweep;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::RemovedAroundWorktree;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::RemovedWorktree;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::UnfinishedWorktree;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::UnprovenWorktree;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_kept_retry::{
    RememberedKept,
    forget_kept,
    landing_still_stands,
    remember_kept,
    remembered_kept,
};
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
use std::collections::{
    HashMap,
    HashSet,
};
use std::path::{
    Path,
    PathBuf,
};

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
    let landed: Vec<LandedCandidate> = match candidates_landed_by_merge(
        place.context,
        place.cwd,
        place.common_dir,
        before,
        now,
        landed_branch,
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
    return sweep_selected(place, &landed, sweep);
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
) -> LandedSweep {
    let sweep: LandedSweep = LandedSweep {
        landed_branch: record.landed_branch.clone(),
        ..LandedSweep::default()
    };
    return sweep_selected(place, &record.candidates, sweep);
}

/// What:
///  Tell the service once,
///  keeping the first refusal for every later candidate.
/// Why:
///  `examine_and_remove` asks a named type rather than a capturing closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TellTheServiceOnce { tell(context, gitDir) { if (this.wakeFailed) return this.wakeFailed; return this.place.told(context, gitDir); } }
/// ```
struct TellTheServiceOnce<'place, 'inner> {
    wake_failed: &'place std::cell::RefCell<Option<String>>,
    place: &'place LandedPlace<'inner>,
}

impl crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake_hand_over::TheServiceTold for TellTheServiceOnce<'_, '_> {
    fn tell(&self, context: &GitContext, git_dir: &Path) -> Result<(), String> {
        if let Some(already) = self.wake_failed.borrow().as_ref() {
            return Err(already.clone());
        }
        let answer: Result<(), String> = self.place.told.tell(context, git_dir);
        if let Err(reason) = &answer {
            *self.wake_failed.borrow_mut() = Some(reason.clone());
        }
        return answer;
    }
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
) -> LandedSweep {
    if candidates.is_empty() {
        return sweep;
    }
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
    let mut examined_this_sweep: HashSet<PathBuf> = HashSet::new();
    for one in &registered {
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
        let mut past: Vec<String> = Vec::new();
        let examined: Examined = examine_and_remove(
            place,
            &told,
            one,
            registered.as_slice(),
            &LinuxOperations,
            &mut past,
            place.current_root,
        );
        record_examined(
            place,
            one,
            OutcomeOfOne {
                branch: branch.as_str(),
                destination: sweep_destination.as_str(),
                tip,
                source_root: place.current_root,
                examined,
                past,
            },
            &mut sweep,
        );
    }
    // A worktree an earlier sweep kept is examined again by this later sweep,
    // with every guard the sweep uses now, and only after its original identity and landed tip still hold.
    retry_remembered(
        place,
        &told,
        earlier_kept.as_slice(),
        registered.as_slice(),
        &examined_this_sweep,
        &mut sweep,
    );
    return sweep;
}

/// What:
///  What one examined worktree came to,
///  with the branch,
///  landed tip,
///  source worktree and past programs its outcome needs.
/// Why:
///  The current candidate and a remembered one record the same facts,
///  and one value keeps the booking function within a readable parameter count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OutcomeOfOne = { branch: string; tip?: string; sourceRoot?: string; examined: Examined; past: string[] };
/// ```
struct OutcomeOfOne<'a> {
    /// The branch the worktree held.
    branch: &'a str,
    /// Reuse the first landing's destination on later sweeps.
    destination: &'a str,
    /// The commit the merge landed on that branch.
    tip: &'a str,
    /// The worktree the ignored files were compared with.
    source_root: Option<&'a Path>,
    /// What the examination came to.
    examined: Examined,
    /// The programs its process proof went past.
    past: Vec<String>,
}

/// What:
///  Put what one examined worktree came to into the sweep's answer,
///  and remember or forget its retry record by that answer.
/// Why:
///  A worktree kept now is tried again by a later sweep,
///  one handed over is remembered until the service finishes it,
///  and one that is gone or cannot be proven the wrapper made is answered for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordExamined(place, registration, outcome, sweep)
/// ```
fn record_examined(
    place: &LandedPlace<'_>,
    one: &RegisteredWorktree,
    outcome: OutcomeOfOne<'_>,
    sweep: &mut LandedSweep,
) {
    let OutcomeOfOne {
        branch,
        destination,
        tip,
        source_root,
        examined,
        past,
    } = outcome;
    match examined {
        Examined::Removed => {
            forget_kept(place.common_dir, one.worktree.as_path());
            sweep.removed.push(RemovedWorktree {
                worktree: one.worktree.clone(),
                branch: branch.to_owned(),
                past_programs: past,
            });
        }
        Examined::RemovedAround(left) => {
            forget_kept(place.common_dir, one.worktree.as_path());
            sweep.removed_around.push(RemovedAroundWorktree {
                worktree: one.worktree.clone(),
                branch: branch.to_owned(),
                left,
                past_programs: past,
            });
        }
        Examined::EmptiedAround => {
            forget_kept(place.common_dir, one.worktree.as_path());
            sweep.removed_emptied.push(RemovedWorktree {
                worktree: one.worktree.clone(),
                branch: branch.to_owned(),
                past_programs: past,
            });
        }
        Examined::Unfinished(report) => {
            forget_kept(place.common_dir, one.worktree.as_path());
            sweep.unfinished.push(UnfinishedWorktree {
                worktree: one.worktree.clone(),
                branch: branch.to_owned(),
                report,
                past_programs: past,
            });
        }
        Examined::Refused(report) => {
            remember_outcome(place, one, branch, destination, tip, source_root);
            sweep.refused.push(KeptWorktree {
                worktree: one.worktree.clone(),
                branch: branch.to_owned(),
                why: report,
            });
        }
        Examined::Handed(record) => {
            remember_outcome(place, one, branch, destination, tip, source_root);
            sweep.handed_over.push(HandedOverWorktree {
                worktree: one.worktree.clone(),
                branch: branch.to_owned(),
                record,
                past_programs: past,
            });
        }
        Examined::Kept(why) => {
            remember_outcome(place, one, branch, destination, tip, source_root);
            sweep.kept.push(KeptWorktree {
                worktree: one.worktree.clone(),
                branch: branch.to_owned(),
                why,
            });
        }
        Examined::Unproven => {
            forget_kept(place.common_dir, one.worktree.as_path());
            sweep.unproven.push(UnprovenWorktree {
                worktree: one.worktree.clone(),
                branch: branch.to_owned(),
            });
        }
        Examined::Held => sweep.held += 1,
    }
}

/// What:
///  Write the retry record of one kept worktree,
///  or log why it could not be written.
/// Why:
///  The record is what a later sweep reads,
///  and a write that fails costs only that retry and must not fail the merge whose sweep it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rememberOutcome(place, registration, branch, tip, sourceRoot)
/// ```
fn remember_outcome(
    place: &LandedPlace<'_>,
    one: &RegisteredWorktree,
    branch: &str,
    destination: &str,
    tip: &str,
    source_root: Option<&Path>,
) {
    let record: RememberedKept = RememberedKept {
        worktree: one.worktree.clone(),
        registration: one.admin.clone(),
        identity: identity_standing_there(one.worktree.as_path(), one.admin.as_path()),
        branch: branch.to_owned(),
        destination: destination.to_owned(),
        tip: tip.to_owned(),
        source_root: source_root.map(Path::to_path_buf),
    };
    if let Err(reason) = remember_kept(place.common_dir, &record) {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
            "worktreeLandedRemoval",
            format!(
                "the retry record of the kept worktree {} was not written: {reason}",
                one.worktree.display()
            )
            .as_str(),
        );
    }
}

/// What:
///  Examine every kept landed worktree a later sweep remembers,
///  after proving the same worktree and branch still stand.
/// Why:
///  A person may remove a worktree and add another at the same path,
///  or replace its registration,
///  and a changed registration is left alone even if the earlier request settled as done.
///  A branch that moved or changed since the merge landed it is somebody's new work,
///  which keeps the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// retryRemembered(place, told, earlierKept, registered, examinedThisSweep, sweep)
/// ```
fn retry_remembered(
    place: &LandedPlace<'_>,
    told: &TellTheServiceOnce<'_, '_>,
    earlier_kept: &[RememberedKept],
    registered: &[RegisteredWorktree],
    examined_this_sweep: &HashSet<PathBuf>,
    sweep: &mut LandedSweep,
) {
    for remembered in earlier_kept {
        if examined_this_sweep.contains(&remembered.worktree) {
            continue;
        }
        let Some(one) = registered
            .iter()
            .find(|one| return one.worktree == remembered.worktree)
        else {
            forget_kept(place.common_dir, remembered.worktree.as_path());
            continue;
        };
        // Another landing can write this record after the queued merge took
        // its registration list. Only a merge that saw the worktree can retry it.
        if place.current_root == Some(one.worktree.as_path())
            || !place.registered_before.holds(one.admin.as_path())
        {
            continue;
        }
        match one.worktree.try_exists() {
            Ok(true) => {}
            Ok(false) => {
                forget_kept(place.common_dir, remembered.worktree.as_path());
                continue;
            }
            Err(error) => {
                sweep.kept.push(KeptWorktree {
                    worktree: one.worktree.clone(),
                    branch: remembered.branch.clone(),
                    why: format!(
                        "checking whether the worktree still exists failed ({error}), so the next sweep will check again"
                    ),
                });
                continue;
            }
        }
        if one.admin != remembered.registration {
            let why: String = format!(
                "the worktree {} changed its registration since a sweep kept it, and a changed registration is left alone even if the superseded request settles as done",
                one.worktree.display()
            );
            forget_kept(place.common_dir, remembered.worktree.as_path());
            sweep.kept.push(KeptWorktree {
                worktree: one.worktree.clone(),
                branch: remembered.branch.clone(),
                why,
            });
            continue;
        }
        let standing: String = identity_standing_there(one.worktree.as_path(), one.admin.as_path());
        if standing != remembered.identity {
            let why: String = format!(
                "the worktree {} changed its device and inode identity since a sweep kept it (was {}, now {}), so it is not the worktree the record was written for and it was left exactly as it is",
                one.worktree.display(),
                remembered.identity,
                standing
            );
            forget_kept(place.common_dir, remembered.worktree.as_path());
            sweep.kept.push(KeptWorktree {
                worktree: one.worktree.clone(),
                branch: remembered.branch.clone(),
                why,
            });
            continue;
        }
        if one.branch.is_none() {
            sweep.kept.push(KeptWorktree {
                worktree: one.worktree.clone(),
                branch: remembered.branch.clone(),
                why: String::from(
                    "the worktree has no readable checked-out branch, so a later sweep will check it again",
                ),
            });
            continue;
        }
        if one.branch.as_deref() != Some(remembered.branch.as_str()) {
            let why: String = format!(
                "the worktree {} holds another branch than {} which a sweep kept, so it was left as it is",
                one.worktree.display(),
                remembered.branch
            );
            forget_kept(place.common_dir, remembered.worktree.as_path());
            sweep.kept.push(KeptWorktree {
                worktree: one.worktree.clone(),
                branch: remembered.branch.clone(),
                why,
            });
            continue;
        }
        let current: Option<String> =
            tip_of_branch(place.context, place.common_dir, remembered.branch.as_str());
        if current.is_none() {
            sweep.kept.push(KeptWorktree {
                worktree: one.worktree.clone(),
                branch: remembered.branch.clone(),
                why: format!(
                    "Git could not read the tip of {}, so a later sweep will check it again",
                    remembered.branch
                ),
            });
            continue;
        }
        if current.as_deref() != Some(remembered.tip.as_str()) {
            let why: String = format!(
                "the branch {} moved after this merge landed it, so somebody began to work there again",
                remembered.branch
            );
            forget_kept(place.common_dir, remembered.worktree.as_path());
            sweep.kept.push(KeptWorktree {
                worktree: one.worktree.clone(),
                branch: remembered.branch.clone(),
                why,
            });
            continue;
        }
        match landing_still_stands(place.context, place.common_dir, remembered) {
            Ok(true) => {}
            Ok(false) => {
                forget_kept(place.common_dir, remembered.worktree.as_path());
                sweep.kept.push(KeptWorktree {
                    worktree: one.worktree.clone(),
                    branch: remembered.branch.clone(),
                    why: format!(
                        "{} no longer contains the recorded tip of {}, so the old removal was canceled",
                        remembered.destination, remembered.branch
                    ),
                });
                continue;
            }
            Err(reason) => {
                sweep.kept.push(KeptWorktree {
                    worktree: one.worktree.clone(),
                    branch: remembered.branch.clone(),
                    why: format!(
                        "the merge into {} could not be verified ({reason}), so a later sweep will check again",
                        remembered.destination
                    ),
                });
                continue;
            }
        }
        let mut past: Vec<String> = Vec::new();
        let examined: Examined = examine_and_remove(
            place,
            told,
            one,
            registered,
            &LinuxOperations,
            &mut past,
            remembered.source_root.as_deref(),
        );
        record_examined(
            place,
            one,
            OutcomeOfOne {
                branch: remembered.branch.as_str(),
                destination: remembered.destination.as_str(),
                tip: remembered.tip.as_str(),
                source_root: remembered.source_root.as_deref(),
                examined,
                past,
            },
            sweep,
        );
    }
}

/// The controls of the sweep stay out of the release executable.
#[cfg(test)]
#[path = "worktree_landed_removal_tests.rs"]
mod tests;
