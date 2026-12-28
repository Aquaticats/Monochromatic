//! What:
//!  The line that tells the person what recovery did to a merge whose owner is gone.
//! Why:
//!  A command a person ran to look at the worktree can move the branch onto a merge commit that a killed merge
//!  started,
//! and it can finish a merge that was saved on a side ref;
//! both are state changes the person did not ask for,
//! so they are said on standard error,
//! and the wording lives in a file of its own so the file that decides what recovery does stays readable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function recoveryNotice(outcome: MergeRecoveryOutcome): string | undefined;
//! ```

use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::{
    MergeRecoveryAction,
    MergeRecoveryOutcome,
};
/// A borrowed filesystem path.
use std::path::Path;

/// What:
///  A ref name as a person reads it:
///  `feature` rather than `refs/heads/feature`,
///  and `v1` rather than `refs/tags/v1`.
/// Why:
///  Both names a line prints are full ref names the record keeps,
///  and a line that tells the person what they typed must name it the way they typed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shortName = (reference: string) => reference.replace(/^refs\/(heads|tags)\//, '');
/// ```
fn short_ref_name(reference: &str) -> &str {
    // What: the head of a branch's full name, whose two segments are removed to read the branch's own name.
    // Why:  `refs/heads/` is how Git stores a local branch, and no person types it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heads = 'refs/heads/'; const tags = 'refs/tags/';
    // ```
    let heads: &str = "refs/heads/";
    let tags: &str = "refs/tags/";
    // What: the name without that prefix, or the whole reference when it names neither.
    // Why:  a remote-tracking branch or a head Git wrote some other way is named as it stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return reference.startsWith(heads) ? reference.slice(heads.length) : reference.startsWith(tags) ? reference.slice(tags.length) : reference;
    // ```
    if let Some(rest) = reference.strip_prefix(heads) {
        return rest;
    }
    if let Some(rest) = reference.strip_prefix(tags) {
        return rest;
    }
    // What: the reference itself, which is the tail expression of this branch of the function.
    // Why:  a caller still needs a name, and this one is the best the record holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return reference;
    // ```
    return reference;
}

/// What:
///  The line for a parked merge that landed once the typed branch merged cleanly.
/// Why:
///  The command moved the person's branch to a merge they typed earlier and removed a ref,
///  so it says what the branch names now,
///  what it merged,
///  and that the merge commit saved at the conflict went.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theParkedMergeLanded(sideRef, typed, target, saved, merged) { return `... the parked merge ... landed ...`; }
/// ```
pub(crate) fn the_parked_merge_landed(
    side_ref: &str,
    typed: &str,
    target: &str,
    saved: &str,
    merged: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the parked merge saved on {side_ref} landed: {typed} now merges cleanly into {target}, so {target} now names {merged}, the merge commit. The side reference {side_ref} is gone, and the conflict commit saved earlier ({saved}) is named by nothing any more, so a collection may drop it.\n",
        typed = short_ref_name(typed),
        target = short_ref_name(target)
    );
}

/// What:
///  The line for a parked merge dropped because the typed branch no longer exists.
/// Why:
///  A parked merge whose branch is gone can never land,
///  and a person who wonders where it went reads why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theParkedMergeDroppedForABranchThatIsGone(typed, target) { return `... is gone ...`; }
/// ```
pub(crate) fn the_parked_merge_dropped_for_a_branch_that_is_gone(
    typed: &str,
    target: &str,
    side_ref: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the parked merge of {typed} into {target} is dropped because {typed} no longer exists, so it cannot land; {target}, its files and its index are as they were, and the side reference {side_ref} is gone.\n",
        typed = short_ref_name(typed),
        target = short_ref_name(target)
    );
}

/// What:
///  The line for a parked merge dropped because the target already contains the typed branch.
/// Why:
///  There is nothing left to land,
///  and the line says the parked merge went for that reason and nothing else changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theParkedMergeDroppedAsAlreadyContained(typed, target, sideRef) { return `... already contains ...`; }
/// ```
pub(crate) fn the_parked_merge_dropped_as_already_contained(
    typed: &str,
    target: &str,
    side_ref: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the parked merge of {typed} into {target} is dropped because {target} already contains {typed}, so there is nothing to land; {target}, its files and its index are as they were, and the side reference {side_ref} is gone.\n",
        typed = short_ref_name(typed),
        target = short_ref_name(target)
    );
}

/// What:
///  The line for a merge that is saved on its side ref and waits for another program to let go of the index lock.
/// Why:
///  The command goes on at once instead of waiting out the ceiling,
/// so it has to say where the merge is and what finishes it;
/// otherwise a person who ran `git rev-parse HEAD` learns that their branch has not moved and nothing more.
///  The line names where the merge is saved and the lock,
/// never the wrapper's own record files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: the merge saved on ${sideRef} waits for ${lock}; ...`
/// ```
pub fn saved_merge_waits_for_the_index_lock(
    target: &str,
    side_ref: &str,
    lock: &Path,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the merge saved for {target} on {side_ref} waits for the index lock ({lock}), and nothing of it \
         is in the checkout yet, so this command goes on without waiting for it. A command run once that lock is free finishes the \
         merge; if {target} has moved by then, it makes the merge again on what {target} holds, or says why it cannot. The edits you \
         make meanwhile to files the merge does not change are kept.\n",
        lock = lock.display()
    );
}

/// What:
///  The line for a merge that is saved on its side ref and waits for a branch or packed-refs lock another program holds.
/// Why:
///  A saved merge behind a lock that stays waits whole and the command goes on,
///  so it has to say where the merge is,
///  which lock it waits for,
///  and what finishes it;
///  otherwise a person who ran a command learns that their branch has not moved and nothing more.
///  The line names where the merge is saved and the lock,
/// never the wrapper's own record files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: the merge saved on ${sideRef} waits for ${lock}; ...`
/// ```
pub(crate) fn saved_merge_waits_for_the_branch_lock(
    target: &str,
    side_ref: &str,
    lock: &Path,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the merge saved for {target} on {side_ref} waits for the branch lock ({lock}), and nothing of it \
         is in the checkout yet, so this command goes on without waiting for it. A command run once that lock is free finishes the \
         merge; if {target} has moved by then, it makes the merge again on what {target} holds, or says why it cannot. The edits you \
         make meanwhile to files the merge does not change are kept.\n",
        lock = lock.display()
    );
}

/// What:
///  The line that tells the person what recovery did to a merge whose owner is gone,
/// for the outcomes that changed the checkout,
/// or nothing for the outcomes that changed nothing.
/// Why:
///   A command a person ran to look at the worktree can move the branch onto a merge commit that a killed merge
///  started;
/// that is a state change the person did not ask for,
/// and the only record of it was a debug line
///  (`doc/planning/cli-git-merge-and-repair-route-findings-on-main.md`,
/// finding 1).
///  A discarded record,
/// a live owner's record and one whose branch already names the merge changed nothing of the branch,
/// so they say nothing.
/// The line names the ref and the commit,
/// never the wrapper's own record files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recoveryNotice(outcome: MergeRecoveryOutcome): string | undefined;
/// ```
pub fn recovery_notice(outcome: &MergeRecoveryOutcome) -> Option<String> {
    let reference: &str = outcome.target_ref.as_deref().unwrap_or("HEAD (detached)");
    // What: what the person's own edits look like after a finish, which the record's capture decides.
    // Why:  the carry printed a line for every file that needs a look; this says where the rest of their edits are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const edits = outcome.carried ? 'Your uncommitted edits ... are on top of it' : 'The files it changes held no uncommitted edit of yours';
    // ```
    let edits: &str = match outcome.carried {
        true => {
            "Your uncommitted edits to the files it changes are on top of it, except where a line above says otherwise."
        }
        false => "The files it changes held no uncommitted edit of yours to carry.",
    };
    return match outcome.action {
        // A merge that was saved was neither interrupted nor in the checkout, so its line says neither.
        MergeRecoveryAction::Completed => match outcome.side_ref.as_deref() {
            Some(side_ref) => Some(format!(
                "monochromatic-git-policy-cli: finished the merge saved on {side_ref}: {reference} now names {}, the merge commit, and \
                 its changes are in the index and the files. {edits}\n",
                outcome.new_oid
            )),
            None => Some(format!(
                "monochromatic-git-policy-cli: finished an interrupted merge: {reference} now names {}, the merge commit, and its changes \
                 are in the index and the files. The command that started this merge ended before it moved the branch, so this command \
                 moved it. {edits}\n",
                outcome.new_oid
            )),
        },
        // Reached with nothing of the merge installed and with an install put back alike, so the line says how it stands now.
        MergeRecoveryAction::BranchMoved => Some(format!(
            "monochromatic-git-policy-cli: {reference} moved while a merge was being prepared here, so that merge did not land, and nothing \
             of it is in the index or the files now. Your uncommitted edits are kept.\n"
        )),
        // The merge was reported saved, so it is not dropped: the record goes, and the side ref keeps its commit.
        MergeRecoveryAction::SavedBranchMoved => Some(format!(
            "monochromatic-git-policy-cli: the merge saved on {} does not apply: {reference} moved after it was saved, so it cannot \
             land as it was saved. This merge did not land and the branch was not moved. Nothing of this merge is in the index or the \
             files, and your uncommitted edits are kept. The merge commit {} is kept on that ref, which no record names: land it with \
             `git merge {}`, or delete the ref once you have decided.\n",
            outcome.side_ref.as_deref().unwrap_or("its side ref"),
            outcome.new_oid,
            outcome.new_oid
        )),
        MergeRecoveryAction::OwnerActive
        | MergeRecoveryAction::Discarded
        | MergeRecoveryAction::AlreadyLanded
        | MergeRecoveryAction::IndexHeld(_)
        | MergeRecoveryAction::DeferredRefused
        // A merge that was made again prints its own line where it is made, because the commit it landed is named
        //  there and this answer carries only the commit the record saved first.
        | MergeRecoveryAction::MergedAgain => None,
    };
}
