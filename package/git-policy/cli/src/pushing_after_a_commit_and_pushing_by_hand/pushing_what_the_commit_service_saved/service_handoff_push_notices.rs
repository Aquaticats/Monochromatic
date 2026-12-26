//! What:
//!  What a command says to the person about the pushes this worktree holds:
//! the one sentence per held record,
//! the one sentence for a refusal the queue could not keep beside it,
//! the id of the command a record names,
//! the look over the held and the waiting records that settles what Git already holds,
//! and the id of the command a record names.
//! Why:
//!  The record is the only place these states exist,
//! so each line is read from the records themselves and can never disagree with them,
//! while the hand-off that writes those records (`service_handoff.rs`) sits elsewhere.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! heldPushNotices(gitDir, record, wake);
//! ```

use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::held_push_commit_on_the_remote::{
    OnTheRemote,
    RemoteRecord,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::held_push_release_wakes_the_service::WakeTheService;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::service_handoff_queued_push_words::{
    Found,
    queued_push_line,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_held_back_by_a_blocked_commit::named_reason;
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    Holding,
    Verdict,
    holding_in,
    pid_of,
    proven_gone,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The one sentence the worktree says about a held push,
/// and what still holds it.
/// Why:
///   What is known is that the record is held,
/// that the commit's checks have not cleared it,
/// and what a later look found about the command that would have decided them;
/// the sentence says exactly that and names what sends the commit,
/// so a hold is never silent and never waits for something nobody will do.
///  The sentence never claims a commit stays local when nothing stops a push:
/// a record with no verdict holds no branch back (`push_held_back_by_a_blocked_commit.rs`),
/// so the next automatic push of the branch carries the commit,
/// and a record that names no command or whose command ended can only say that and what a person's own push does.
/// A ref that lags the remote cannot make this line false,
/// because the line claims no publication state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// heldPushLine(branchRef, commit, holding, gone)
/// ```
pub fn held_push_line(
    reference: &str,
    commit: &str,
    holding: &Holding,
    gone: bool,
) -> String {
    // A refusal the record holds and no verdict answers is the one state in which this worktree has the gate's words and no reader of
    //  them beside the record: the commit must never be published here, and the line says why nothing has been and what happens next.
    //  It says nothing about the command's liveness, because the refusal is the same whether that command ended or not.
    if holding.verdict == Verdict::Blocked {
        return a_refusal_that_could_not_be_kept(reference, commit, holding.reason.as_str());
    }
    // The command still runs: the wait is its own, the automatic push stops before the commit, and it ends with that command's answer.
    if !holding.holder.is_empty() && !gone {
        let waited: String = format!(
            "the commit {commit} is held: the command that landed it (process {}) has not finished its checks, and the push goes out when it does",
            pid_text(holding.holder.as_str())
        );
        return match reference.is_empty() {
            true => format!("{waited}, and a push you make yourself sends it"),
            false => format!("{waited}, and a push you make of {reference} sends it"),
        };
    }
    // A record that names no command, and one whose command ended, holds nothing back: no push stops before the commit, so the next
    //  push of the branch carries it, and the line says that instead of claiming the commit stays local.
    let carried: String = match reference.is_empty() {
        true => String::from(
            "the next automatic push of this repository carries the commit if it is not published yet, and a push you make yourself sends it the same way",
        ),
        false => format!(
            "the next automatic push of {reference} carries the commit if it is not published yet, and a push you make of {reference} sends it the same way"
        ),
    };
    return match holding.holder.is_empty() {
        // A record that names no command is one of an earlier release, or one whose hold was written without an answer.
        true => format!(
            "the commit {commit} is held: no command has said whether its checks passed, so this record pushes nothing; {carried}"
        ),
        // The command that would have decided is proven gone, so nothing will ever write a verdict for this commit.
        false => format!(
            "the commit {commit} is held: the command that landed it (process {}) ended before its checks ran, so this record pushes nothing; {carried}",
            pid_text(holding.holder.as_str())
        ),
    };
}

/// What:
///  The one sentence the worktree says about a commit whose refusal the queue could not keep as a verdict beside it,
/// and what still holds it.
/// Why:
///   The refusal is in the held record,
/// and the `blocked` verdict every push reads is not,
///  so the record stays where it is and the line says what holds the commit and what still sends it.
/// A push the person makes of their own branch is forwarded unchanged,
/// which is the one thing that does send such a commit
///  (`work_item_holding.rs`,
/// `block`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// aRefusalThatCouldNotBeKept(branchRef, commit, reason)
/// ```
pub fn a_refusal_that_could_not_be_kept(
    reference: &str,
    commit: &str,
    reason: &str,
) -> String {
    let by_the_person: &str = if reference.is_empty() {
        "a push you make yourself still sends it"
    } else {
        "a push you make of it still sends it"
    };
    return format!(
        "the commit {commit} is held: the checks refused it ({}), and the verdict that stops this branch's push could not be written, so nothing this \
         repository pushes sends it, and {by_the_person}",
        named_reason(reason)
    );
}

/// How a sentence names the command a holder text names,
/// or says that its number could not be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pidText = (holder) => String(pidOf(holder) ?? 'of unknown number');
/// ```
fn pid_text(holder: &str) -> String {
    return match pid_of(holder) {
        Some(pid) => pid.to_string(),
        None => String::from("of unknown number"),
    };
}

/// What:
///  The lines a command says about the pushes this worktree holds,
/// read from the held records themselves.
/// Why:
///   The record is the only place the state exists,
/// so the line cannot disagree with it:
/// a kill between writing the record and writing a second file cannot lose the line,
/// a release cannot leave a stale one,
/// and two commands cannot interleave into either.
/// A release,
/// a block or a claim removes or moves the record,
///  and the line goes with it.
///   Two proofs settle a record here rather than leaving it named.
/// Git's own record of the branch's remote
///  (`record`) settles a commit a later push of the branch carried,
/// so the line and `git status` agree;
/// a question
///  that answers nothing leaves the line standing.
/// And a record whose own words say what the command that landed the commit
///  decided settles from them once that command is proven gone:
/// a pass becomes a push the service is woken for,
/// a refusal becomes the verdict every later push of the branch stops before,
/// and a record with no verdict stays held with the line saying what holds it
///  (`transaction_owner.rs`).
/// While the command still runs,
/// the wait is its own,
/// and this look leaves the record to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// heldPushNotices(gitDir, record, wake) // one line per held record Git does not already hold, and a settlement for each whose command is gone
/// ```
pub fn held_push_notices(
    git_dir: &Path,
    record: &dyn RemoteRecord,
    wake: &dyn WakeTheService,
) -> Vec<String> {
    return held_push_notices_naming_released(git_dir, record, wake).lines;
}

/// What:
///  The lines about held pushes,
///  with the ids of the records a line calls queued.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeldSaid = { lines: string[]; released: string[] };
/// ```
pub(crate) struct HeldSaid {
    /// The lines the command says.
    pub(crate) lines: Vec<String>,
    /// The ids of the records released from their hold and said as queued.
    pub(crate) released: Vec<String>,
}

/// What:
///  `held_push_notices`,
///  answering also which records it released.
/// Why:
///   A released record keeps its old time,
///  so the look at queued records would name it again in the same command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// heldPushNoticesNamingReleased(gitDir, record, wake): HeldSaid
/// ```
pub(crate) fn held_push_notices_naming_released(
    git_dir: &Path,
    record: &dyn RemoteRecord,
    wake: &dyn WakeTheService,
) -> HeldSaid {
    let work_dir: PathBuf = work_directory(git_dir);
    let held: PathBuf = state_directory(
        work_dir.as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::HELD,
    );
    let Ok(listing) = std::fs::read_dir(held.as_path()) else {
        return HeldSaid {
            lines: Vec::new(),
            released: Vec::new(),
        };
    };
    let mut lines: Vec<String> = Vec::new();
    let mut said_queued: Vec<String> = Vec::new();
    // One wake for every record this command released, sent once at the end: a released push runs the next time the service looks,
    //  and a command that says the push is queued wakes it rather than waiting for the next commit.
    let mut released: bool = false;
    // The push records this command settled or removed here, by the id the service holds their values against.
    let mut forgotten: Vec<String> = Vec::new();
    for entry in listing.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        let Some(commit) =
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::object_of_a_record_name(name.as_str())
        else {
            continue;
        };
        // A record that cannot be read still names its commit through its own file name, and its branch is unknown: the line is
        //  said with the branch the record would have carried when it can be read, and without a branch otherwise.
        //  A named pipe at its name answers as unreadable at once (`crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text`) instead of waiting on.
        let text: Option<String> =
            crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(&entry.path()).ok();
        let item: Option<WorkItem> = text.clone().and_then(work_item_of);
        let branch: String = item.as_ref().map_or_else(String::new, branch_of);
        if !branch.is_empty() && record.on_the_remote(branch.as_str(), commit) == OnTheRemote::There
        {
            // Git holds the commit in the branch's remote, so the push this record would make has been made by another push of the
            //  branch. Nothing waits on it: it is settled where a finished push goes.
            settle_held(work_dir.as_path(), name.as_str());
            forgotten.push(name.clone());
            continue;
        }
        let holding: Holding = text.as_deref().map_or_else(Holding::undecided, holding_in);
        // Only a proven-gone command settles a record: while the command that landed the commit lives, the wait is its own, and a
        //  record it is about to promote or forget is not this command's to decide (`transaction_owner.rs`).
        let gone: bool = proven_gone(holding.holder.as_str());
        if gone {
            match holding.verdict {
                // The checks passed and nothing is left to run the record: it becomes runnable, and this command says so.
                Verdict::Passed => {
                    if crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::promote(
                        work_dir.as_path(),
                        name.as_str(),
                    ) {
                        released = true;
                        said_queued.push(name.clone());
                        // The record became runnable in this command, so it has not waited at all.
                        lines.push(queued_push_line(
                            branch.as_str(),
                            commit,
                            std::time::Duration::ZERO,
                            &Found::Released,
                            None,
                        ));
                        continue;
                    }
                }
                // The checks refused the commit and nothing is left to write the verdict: it is settled exactly as the command that
                //  refused it would have settled it, so the commit stays local and the next push of the branch stops before it. The
                //  record is given up only once that verdict is kept. When it cannot be, the record is the only copy of the gate's words
                //  and a refusal it states is one of the verdicts that stop a push, so it is left where it is and the line says what holds
                //  the commit and what still sends it.
                Verdict::Blocked => {
                    if let Some(found) = item.as_ref() {
                        if crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::block(
                            work_dir.as_path(),
                            found,
                            holding.reason.as_str(),
                        ) {
                            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::forget_held(
                                work_dir.as_path(),
                                name.as_str(),
                            );
                            forgotten.push(name.clone());
                            continue;
                        }
                        // The verdict could not be written, so this record is the only statement that the commit stays local: it is
                        //  left where it is and the line below says what holds it.
                        lines.push(a_refusal_that_could_not_be_kept(
                            branch.as_str(),
                            commit,
                            holding.reason.as_str(),
                        ));
                        continue;
                    }
                }
                // No verdict was ever written: the commit stays local, and the line says what holds it.
                Verdict::Undecided => {}
            }
        }
        lines.push(held_push_line(branch.as_str(), commit, &holding, gone));
    }
    if released {
        wake.wake(git_dir);
    }
    // The service learns nothing else about a record this command settled: the values it was given are given up now.
    wake.forget_programs(git_dir, forgotten.as_slice());
    return HeldSaid {
        lines,
        released: said_queued,
    };
}

/// What:
///  Moves a push record whose commit Git holds in the branch's remote to `done`,
/// from the state it waits in.
/// Why:
///   `done` is the state a settlement already has,
/// so the record stays known to the queue (a repeat landing adds nothing) and stops being a thing no round may run.
/// A move that fails leaves the record where it is,
/// which costs a line that is still true of the record and loses nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settle = (workDir, state, id) => { mkdirp(join(workDir, 'done')); rename(join(workDir, state, id), join(workDir, 'done', id)); };
/// ```
pub(super) fn settle_where_a_push_that_was_made_is_kept(
    work_dir: &Path,
    state: &str,
    name: &str,
) {
    let done: PathBuf = state_directory(
        work_dir,
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::DONE,
    );
    if crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all(done.as_path()).is_err() {
        return;
    }
    let from: PathBuf = state_directory(work_dir, state).join(name);
    let settled: PathBuf = done.join(name);
    if std::fs::rename(from, settled.as_path()).is_ok() {
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_settling::stamp_a_record_settled_now(settled.as_path());
    }
}

/// What:
///  Moves a held record whose commit Git holds in the branch's remote to `done`,
/// where the queue keeps a push that was made.
/// Why:
///   `done` is the state a settlement already has,
/// so the record stays known to the queue (a repeat landing adds nothing) and stops being a thing no round may run.
/// A move that fails leaves the record held,
/// which costs a line that is still true of the record and loses nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settleHeld = (workDir, id) => { mkdirp(join(workDir, 'done')); rename(join(workDir, 'held', id), join(workDir, 'done', id)); };
/// ```
fn settle_held(
    work_dir: &Path,
    name: &str,
) {
    settle_where_a_push_that_was_made_is_kept(
        work_dir,
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::HELD,
        name,
    );
}

/// The branch one held record names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const branchOf = (item) => item.branchRef;
/// ```
fn branch_of(item: &WorkItem) -> String {
    return item.branch_ref.clone();
}

/// The item one held record's text holds,
/// or nothing when it cannot be read.
pub(super) fn work_item_of(text: String) -> Option<WorkItem> {
    return WorkItem::decode(text.as_str()).ok();
}
