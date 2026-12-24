//! What:
//!  The end of the records one round set aside because this service cannot see every program:
//!  the person is told of each once,
//!  and each goes back to the queue with its tries untouched.
//! Why:
//!  A record left claimed would be counted as tried when its lease ran out,
//!  and after a few tries given up without a word.
//!  A record back in the queue wakes nobody by itself,
//!  holds nothing else up,
//!  and is taken by the next service that looks and can see.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! held = await handBackTheUnjudged(held, workDir);
//! ```

/// Import the quoting of a path for a shell.
/// What:
///  It writes a path so that a shell reads it as one word,
/// quoted only where it must be.
/// Why:
///  The notice holds a command the person may paste.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { quote } from 'shell-quote';
/// ```
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options;
/// Import the queue's record of one piece of work.
/// What:
///  `WorkItem` names the work,
/// `Claimed` is a record this drain holds.
/// Why:
///  The notice is worded from the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorkItem, Claimed } from './work_item_record';
/// ```
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    Claimed,
    WorkItem,
};
/// Import the store of the notices a command shows.
/// What:
///  `record_waiting_removal` keeps the words once for each piece of work.
/// Why:
///  The service has no person in front of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordWaitingRemoval } from './worktree_waiting_removal_notices';
/// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_waiting_removal_notices::record_waiting_removal;
/// Import the record a merge's sweep was written with.
/// What:
///  It lists the branches the merge landed.
/// Why:
///  A sweep names no folder,
/// so the notice names the branches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSweepRecord } from './worktree_landed_sweep_record';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::read_sweep_record;
/// Import the name of a kept leftover folder's records.
/// What:
///  A record's reference says which kind of removal it asks for.
/// Why:
///  A leftover folder is no worktree,
/// so no Git command removes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LEFTOVER_WORKTREE_REFERENCE } from './worktree_removal_leftover_records';
/// ```
/// Import the mark of a removal a kill cut short.
/// What:
///     `CUT_SHORT_REMOVAL_REFERENCE` stands in a queued record in place of a branch.
/// Why:
///     Its words differ from those of a removal not yet begun.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CUT_SHORT_REMOVAL_REFERENCE } from './finishesARemovalCutShort';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_a_removal_cut_short::CUT_SHORT_REMOVAL_REFERENCE;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_records::LEFTOVER_WORKTREE_REFERENCE;
/// Import the drain's own claims.
/// What:
///  `HeldClaims` is the list of records this drain holds.
/// Why:
///  The set-aside records are among them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HeldClaims } from './service_claim_renewal';
/// ```
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_claim_renewal::HeldClaims;
/// Import the settling of claims as a job of the blocking pool.
/// What:
///  `settle_all_awaiting` moves claimed records to a state.
/// Why:
///  Back to the queue is such a state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { settleAll } from './service_work_storage_claims_awaited';
/// ```
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_storage_claims_awaited::settle_all_awaiting;
/// Import the runner of one storage step off the drain's thread.
/// What:
///  It runs the closure on the blocking pool and waits no longer than a ceiling.
/// Why:
///  Writing a notice reads and writes files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aStorageStepAwaited, refused } from './service_work_storage_step_awaited';
/// ```
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_storage_step_awaited::{
    a_storage_step_awaited_no_longer_than,
    refused,
};
/// Import the ceiling one step on the queue's own state is waited for.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::AFTER_COMMIT_STATE_CEILING;
/// Import the line writer of the service's log.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;
/// Import the queue's state that a claim goes back to.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PENDING;
/// Import the kind of a queued record.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
/// Import the borrowed and the owned path.
use std::path::{
    Path,
    PathBuf,
};

/// The way a drain's claims are set aside.
/// What:
///  A second `impl` block of `HeldClaims`,
///  TS's methods added to a class from another file.
/// Why:
///  The method stands with the step that takes the records back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// HeldClaims.prototype.setAside = function (claimed, why) { this.setAside.push([claimed, why]); };
/// ```
impl HeldClaims {
    /// What:
    ///  Keep a held claim aside for the drain to hand back,
    ///  with why.
    ///  `borrow_mut` writes through the shared `&self`,
    ///  and `push` appends.
    /// Why:
    ///  Work this service cannot do is neither settled nor tried.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setAside(claimed: Claimed, why: string): void
    /// ```
    pub(super) fn set_aside(
        &self,
        claimed: Claimed,
        why: String,
    ) {
        self.set_aside.borrow_mut().push((claimed, why));
    }
}

/// What:
///  Tell the person of every record set aside,
///  then put each back into the queue.
///  `Option<HeldClaims>` hands the claims back,
///  or nothing when a storage step got no answer,
///  the shape every settling step of the drain has.
/// Why:
///  This is the one end of work this service may not judge,
///  whatever handler said so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function handBack(held: HeldClaims, workDir: string): Promise<HeldClaims | undefined>
/// ```
pub(super) async fn hand_back_the_unjudged(
    held: HeldClaims,
    work_dir: &Path,
) -> Option<HeldClaims> {
    // `take` moves the list out and leaves an empty one.
    let set_aside: Vec<(Claimed, String)> = held.set_aside.take();
    if set_aside.is_empty() {
        return Some(held);
    }
    // What: the pairs split into the records and what to tell of each.
    // Why:  the telling runs on another thread and needs its own copies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const told = setAside.map(([claimed, why]) => [claimed.item, why]);
    // ```
    let mut records: Vec<Claimed> = Vec::new();
    let mut to_tell: Vec<(WorkItem, String)> = Vec::new();
    for (claimed, why) in set_aside {
        to_tell.push((claimed.item.clone(), why));
        records.push(claimed);
    }
    // What: `move ||` is a closure that owns what it uses; `.await` waits for the job.
    // Why:  no file is read or written on the drain's own thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await aStorageStep(() => toTell.forEach(([item, why]) => tellThePerson(item, why)));
    // ```
    let told: Result<(), String> = a_storage_step_awaited_no_longer_than(
        AFTER_COMMIT_STATE_CEILING,
        "the notice of the removals that wait",
        "the person may not be told of them",
        move || {
            for (item, why) in &to_tell {
                tell_the_person(item, why.as_str());
            }
        },
    )
    .await;
    if let Err(said) = told {
        refused(said.as_str());
    }
    return settle_all_awaiting(held, work_dir, records, PENDING).await;
}

/// What:
///  Keep the notice of one waiting record,
///  once.
/// Why:
///  If no service that can see ever comes,
///  these words are all the person hears.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tellThePerson(item: WorkItem, why: string): void
/// ```
fn tell_the_person(
    item: &WorkItem,
    why: &str,
) {
    // The removal's records name the common Git directory as their own.
    let common_dir: &Path = item.git_dir.as_path();
    let words: String = format!(
        "monochromatic-git-policy-cli: a commit service that cannot see every program of this computer (it {why}) \
         removed nothing, so {} still waits in the queue. To let a service that can see do it, make a commit in this \
         repository from a terminal outside any sandbox or container. Or {}.",
        what_waits(item),
        by_hand(item)
    );
    if let Err(problem) = record_waiting_removal(common_dir, item.id().as_str(), words.as_str()) {
        warn(format!("the person could not be told of a removal that waits: {problem}").as_str());
    }
}

/// What:
///  The words that name what waits.
/// Why:
///  Each kind of record names its work differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatWaits(item: WorkItem): string
/// ```
fn what_waits(item: &WorkItem) -> String {
    if item.kind == WorkKind::LandedSweep {
        return format!("the removal of the worktrees of {}", landed_branches(item));
    }
    if item.branch_ref == LEFTOVER_WORKTREE_REFERENCE {
        return format!("the look at the leftover folder {}", item.parent);
    }
    if item.branch_ref == CUT_SHORT_REMOVAL_REFERENCE {
        return format!(
            "the deletion of what is left of the removed worktree {}",
            item.parent
        );
    }
    return format!("the removal of the worktree {}", item.parent);
}

/// What:
///  What the person may do without any service.
/// Why:
///  It is the way out where no service that can see ever comes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function byHand(item: WorkItem): string
/// ```
fn by_hand(item: &WorkItem) -> String {
    if item.kind == WorkKind::LandedSweep {
        return String::from(
            "remove each yourself with `git worktree remove <its folder>` when nothing there is yours (`git worktree list` shows the folders)",
        );
    }
    if item.branch_ref == LEFTOVER_WORKTREE_REFERENCE {
        return String::from("delete that folder yourself when nothing there is yours");
    }
    if item.branch_ref == CUT_SHORT_REMOVAL_REFERENCE {
        return String::from("delete that folder yourself when nothing there is yours");
    }
    // `PathBuf::from` reads the text as a path; the quoting takes its bytes.
    let folder: PathBuf = PathBuf::from(item.parent.as_str());
    let operand: String = operand_after_the_end_of_options(folder.as_os_str().as_encoded_bytes());
    return format!(
        "remove it yourself with `git worktree remove {operand}` when nothing there is yours"
    );
}

/// What:
///  The branches one sweep's record names,
///  or words that stand for them when it cannot be read.
/// Why:
///  A person knows a worktree by its branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function landedBranches(item: WorkItem): string
/// ```
fn landed_branches(item: &WorkItem) -> String {
    // `let .. else` leaves early with the general words.
    let Ok(record) = read_sweep_record(item.git_dir.as_path(), item.id().as_str()) else {
        return String::from("the branches a merge landed");
    };
    let mut names: Vec<&str> = Vec::new();
    for candidate in &record.candidates {
        names.push(candidate.reference.as_str());
    }
    // `join` puts the text between the names, TS's `names.join(', ')`.
    return names.join(", ");
}

/// Controls of the whole path stay out of the release executable.
#[cfg(test)]
#[path = "service_work_removals_that_wait_tests.rs"]
mod tests;
