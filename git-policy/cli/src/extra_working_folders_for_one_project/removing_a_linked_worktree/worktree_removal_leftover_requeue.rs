//! What:
//!  What one wrapper command does with the small folder of leftover proofs:
//!  queue a look only for a kept folder whose `main` moved or whose blocker changed or went.
//! Why:
//!  A kept folder is not walked again after every command:
//!  a look can answer differently only when `main` names another commit or the entry that kept the folder changed or went.
//!  The command reads only the small proof folder and the exact queue names of the folders it asks about,
//!  so a repository with no leftover folder pays one failed open and never more for a longer queue.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const queued = requeueLeftoversForACommand(context, commonDir);
//! ```

/// Import the Git setup and the main commit reader.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_main_rules::main_commit;
/// Import the proof folder and its blocker check.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_proofs::{
    LeftoverProof,
    blocker_changed,
    read_proofs,
    remove_proof,
};
/// Import the queue helpers that work from one folder's identity.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_records::{
    LeftoverStanding,
    LeftoverState,
    leftover_work_item,
    requeue_leftover,
    standing_of_leftover,
    state_of_leftover,
};
/// Import owned paths.
use std::path::Path;

/// What:
///  Queue one look for every kept leftover folder whose `main` moved or whose blocker changed or went,
///  drop proofs whose folder is gone or is no longer the recorded leftover,
///  and answer whether this command queued or still has work the service must be woken for.
/// Why:
///  One proof record is one folder,
///  and the command reads only the proof folder and the exact queue record instead of every settled job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requeueLeftoversForACommand(context: GitContext, commonDir: string): boolean
/// ```
pub(crate) fn requeue_leftovers_for_a_command(
    context: &GitContext,
    common_dir: &Path,
) -> bool {
    // What: the proofs this repository holds.
    // Why: an absent proof folder is one failed open and nothing else.
    // In TS you'd write (pseudocode):
    // ```ts
    // const proofs = readProofs(commonDir);
    // ```
    let proofs: Vec<LeftoverProof> = read_proofs(common_dir);
    // What: whether the service must be woken.
    // Why: a queued look already waiting still owes a wake when its command was killed before waking it.
    // In TS you'd write (pseudocode):
    // ```ts
    // let queued = false;
    // ```
    let mut queued: bool = false;
    // What: the commit main names now, when it can be resolved.
    // Why: a command with no proof never starts Git just to ask.
    // In TS you'd write (pseudocode):
    // ```ts
    // const main = mainCommit(context, commonDir)?.toString();
    // ```
    let mut current_main: Option<String> = None;
    let mut main_resolved: bool = false;
    for proof in proofs {
        // What: the queue item for this folder from its recorded identity.
        // Why: a folder that is gone or replaced by another object is no longer this proof's leftover.
        // In TS you'd write (pseudocode):
        // ```ts
        // const item = leftoverWorkItem(commonDir, proof.target); if (!item || item.oid !== proof.identity) { removeProof(...); continue; }
        // ```
        let Some(item) = leftover_work_item(common_dir, proof.target.as_str()) else {
            remove_proof(common_dir, proof.target.as_str());
            continue;
        };
        if !crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_proofs::leftover_identity_matches(
            proof.identity.as_str(),
            Path::new(proof.target.as_str()),
        ) || !matches!(
                standing_of_leftover(common_dir, &item),
                LeftoverStanding::StillLeftover
            )
        {
            remove_proof(common_dir, proof.target.as_str());
            continue;
        }
        if !main_resolved {
            current_main = match main_commit(context, common_dir) {
                Ok(found) => Some(found.as_str().to_owned()),
                Err(_) => None,
            };
            main_resolved = true;
        }
        // What: whether main now names another commit than the proof's last look compared with.
        // Why: a moved main changes what the folder must equal.
        // In TS you'd write (pseudocode):
        // ```ts
        // const mainMoved = currentMain !== undefined && currentMain !== proof.main;
        // ```
        let main_moved: bool = match (&current_main, proof.main.as_ref()) {
            (Some(now), Some(before)) => now != before,
            (Some(_now), None) => true,
            (None, _before) => false,
        };
        // What: whether the entry that kept the folder changed or went.
        // Why: one `lstat` of the blocker answers it without walking the folder.
        // In TS you'd write (pseudocode):
        // ```ts
        // const blockerMoved = blockerChanged(proof);
        // ```
        if !main_moved && !blocker_changed(&proof) {
            continue;
        }
        // What: what the exact queue already holds for this folder.
        // Why: a look already queued is not queued again.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (stateOfLeftover(commonDir, item) === 'queued') { queued = true; continue; }
        // ```
        match state_of_leftover(common_dir, &item) {
            LeftoverState::Queued => queued = true,
            LeftoverState::None | LeftoverState::Done | LeftoverState::Failed => {
                if requeue_leftover(common_dir, &item).is_ok() {
                    queued = true;
                }
            }
        }
    }
    return queued;
}
