//! What:
//!  The sentence one `git worktree remove` of a slot a whole managed clone is
//!  bound to prints when the worktree at that slot is not proven clean.
//! Why:
//!  Git's own removal runs its cleanliness proof only while the count is zero
//!  (`builtin/worktree.c:1464` at Git `v2.56.1`),
//!  and this route reaches the whole clone before Git does,
//!  so without this reading a `git worktree remove` would destroy a clone,
//!  and the files a person never committed would go with it.
//!  The coordinator's pick of 2026-11-28,
//!  with the owner's veto open,
//!  is Git's own gradation:
//!  no force refuses and names `--force`,
//!  and one force passes.
//!  The sentence lives beside the other refusals of the same command,
//!  and apart from them,
//!  as they live apart from the decision that chooses them,
//!  because that decision stays under the linter's line bound.
//!  What it says is chosen by the kind the proof answered,
//!  because a merge in progress,
//!  a flag that hides an edit,
//!  a submodule and a person's edit are four states a person ends in four ways
//!  (issue 6689).
//!  The four states the owner's answer of 2026-11-29 lets a removal pass never
//!  reach this sentence,
//!  so no words here are about a bisect or a rebase the proof reads through
//!  (`worktree_clean_a_removals_proof.rs`
//!  and `SPEC.md`,
//!  "Which states a removal passes without a force").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sentence = aWorktreesCleanlinessSentence('one', refusal);
//! ```

use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::{
    CleanRefusal,
    CleanRefusalKind,
};

/// What:
///  What the proof found,
///  in the worktree's own terms,
///  and what a person does about that kind.
/// Why:
///   One sentence is printed for fourteen kinds,
///  and each kind is ended in its own way:
///  a bisect is reset,
///  a flag is cleared,
///  a submodule is settled,
///  a submodule's own repository is copied out,
///  and a merge is finished or aborted.
///  A kind told as another kind's state is the defect issue 6689 records.
///  A person with a clean bisecting worktree was told about files that are not there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [found, way] = whatTheProofFound({ slot, kind, reason });
/// ```
fn what_the_proof_found(
    slot: &str,
    kind: CleanRefusalKind,
    reason: &str,
) -> (String, String) {
    // What: the slot quoted as a shell reads one word back.
    // Why:  every sentence below prints it as the value of `git -C`, which reads the next word as its path whatever it
    //       begins with, so the quoting is the whole of what those commands need.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedSlot = shellQuote(slot);
    // ```
    let quoted_slot: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(slot.as_bytes());
    return match kind {
        CleanRefusalKind::OperationInProgress("index.lock") => (
            format!(
                "another Git command holds the index lock of the worktree at the slot `{slot}` ({reason}), so nothing reads the index while that command runs"
            ),
            String::from("run the removal again once that command has finished"),
        ),
        CleanRefusalKind::OperationInProgress(name) => {
            let (operation, way): (String, String) = the_operation_named(name, slot);
            (
                format!(
                    "{operation} is in progress in the worktree at the slot `{slot}` ({reason}), so nothing proves the state it stopped at"
                ),
                way,
            )
        }
        CleanRefusalKind::Unreadable => (
            format!(
                "the removal could not prove the worktree at the slot `{slot}` clean ({reason})"
            ),
            format!(
                "read what Git makes of that worktree with `git -C {quoted_slot} status`, fix what it names, and run the removal again"
            ),
        ),
        CleanRefusalKind::Unmerged => (
            format!(
                "the worktree at the slot `{slot}` holds an unmerged entry ({reason}), a conflict nothing has settled"
            ),
            format!(
                "settle that conflict and stage it, or abort the operation that made it (`git -C {quoted_slot} merge --abort`, `git -C {quoted_slot} rebase --abort` or `git -C {quoted_slot} cherry-pick --abort`), and run the removal again"
            ),
        ),
        CleanRefusalKind::IntentToAdd => (
            format!(
                "the worktree at the slot `{slot}` holds an intent-to-add entry ({reason}), whose content is in no commit"
            ),
            format!(
                "commit that entry with `git -C {quoted_slot} add` and `git -C {quoted_slot} commit`, or take it out of the index with `git -C {quoted_slot} reset`, and run the removal again"
            ),
        ),
        CleanRefusalKind::SkipWorktree => (
            format!(
                "the worktree at the slot `{slot}` holds an entry the index marks skip-worktree ({reason}), so Git lists no change to that path whatever the file holds"
            ),
            format!(
                "clear the flag on that entry with `git -C {quoted_slot} update-index --no-skip-worktree` and run the removal again"
            ),
        ),
        CleanRefusalKind::AssumeUnchanged => (
            format!(
                "the worktree at the slot `{slot}` holds an entry the index marks assume-unchanged ({reason}), so Git lists no change to that path whatever the file holds"
            ),
            format!(
                "clear the flag on that entry with `git -C {quoted_slot} update-index --no-assume-unchanged` and run the removal again"
            ),
        ),
        CleanRefusalKind::Submodule => (
            format!(
                "the worktree at the slot `{slot}` holds a submodule ({reason}), and nothing here reads what that submodule's own worktree holds"
            ),
            String::from(
                "commit or discard whatever the submodule holds and run the removal again",
            ),
        ),
        // Git refuses a worktree holding this folder before it reads any gitlink, and the folder is a submodule's own
        // repository: a commit there can be the only copy, so the way forward is to take it out before the force that
        // deletes it.
        CleanRefusalKind::SubmoduleRepository => (
            format!(
                "the worktree at the slot `{slot}` keeps a `modules` folder beside its own Git directory ({reason}), where `git submodule update` puts each submodule's own repository, and Git refuses to move or remove a worktree holding one even where the index names no submodule"
            ),
            String::from(
                "copy each submodule's own repository out of the `modules` folder this names first, because that folder goes with the registration and a commit of yours may be only there",
            ),
        ),
        CleanRefusalKind::NotPlain => (
            format!(
                "the worktree at the slot `{slot}` holds an entry of a kind a reset cannot undo ({reason})"
            ),
            String::from("settle that entry as its kind needs and run the removal again"),
        ),
        CleanRefusalKind::StagedChange => (
            format!(
                "the worktree at the slot `{slot}` holds a staged change the worktree's commit does not ({reason})"
            ),
            format!(
                "commit it or take it out of the index with `git -C {quoted_slot} reset` and run the removal again"
            ),
        ),
        CleanRefusalKind::FileChanged => (
            format!(
                "the worktree at the slot `{slot}` holds modified or untracked files ({reason})"
            ),
            String::from("commit or discard the changes and run the removal again"),
        ),
        CleanRefusalKind::ContentUnproven => (
            format!(
                "the removal could not verify the content of a tracked file in the worktree at the slot `{slot}` ({reason})"
            ),
            format!(
                "check `git -C {quoted_slot} status` to refresh the index, review any changes and retry removal only when the worktree is clean"
            ),
        ),
        CleanRefusalKind::StatStale => (
            format!(
                "the worktree at the slot `{slot}` holds a file whose recorded size, times or inode no longer match it ({reason}), so the proof cannot tell an edit from a stale record"
            ),
            format!(
                "run `git -C {quoted_slot} status` once, which writes that record afresh, and run the removal again"
            ),
        ),
        CleanRefusalKind::Racy => (
            format!(
                "the worktree at the slot `{slot}` holds a file as new as the index ({reason}), so its recorded times prove nothing yet"
            ),
            format!(
                "run `git -C {quoted_slot} status` once, which writes that record afresh, and run the removal again"
            ),
        ),
        CleanRefusalKind::Untracked => (
            format!(
                "the worktree at the slot `{slot}` holds an untracked file that no ignore rule covers ({reason})"
            ),
            String::from(
                "delete that file, add it to `.gitignore`, or commit it, and run the removal again",
            ),
        ),
    };
}

/// What:
///  The operation a mark of the worktree's Git directory names,
///  and the sentence that ends it.
/// Why:
///   A merge,
///  a cherry-pick,
///  a revert and a sequence each have their own abort;
///  a person reading a mark's file name would have to know Git's spelling for
///  each.
///  The marks of a bisect and of a rebase are not here:
///  a removal's proof reads through them,
///  because neither operation changes an index entry or a file
///  (`worktree_clean_state::MARKS_A_REMOVAL_READS_THROUGH`),
///  so no such state reaches this sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [operation, way] = theOperationNamed('MERGE_HEAD', 'one');
/// ```
fn the_operation_named(
    name: &str,
    slot: &str,
) -> (String, String) {
    // What: the slot quoted as a shell reads one word back.
    // Why:  every sentence below prints it as the value of `git -C`, which reads the next word as its path whatever it
    //       begins with, so the quoting is the whole of what those commands need.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedSlot = shellQuote(slot);
    // ```
    let quoted_slot: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(slot.as_bytes());
    return match name {
        "MERGE_HEAD" => (
            String::from("a merge"),
            format!(
                "finish that merge, or abort it with `git -C {quoted_slot} merge --abort`, and run the removal again"
            ),
        ),
        "CHERRY_PICK_HEAD" => (
            String::from("a cherry-pick"),
            format!(
                "finish that cherry-pick, or abort it with `git -C {quoted_slot} cherry-pick --abort`, and run the removal again"
            ),
        ),
        "REVERT_HEAD" => (
            String::from("a revert"),
            format!(
                "finish that revert, or abort it with `git -C {quoted_slot} revert --abort`, and run the removal again"
            ),
        ),
        "sequencer" => (
            String::from("a sequence of picks or reverts"),
            format!(
                "finish that sequence, or abort it with `git -C {quoted_slot} cherry-pick --abort` or `git -C {quoted_slot} revert --abort`, and run the removal again"
            ),
        ),
        _ => (
            String::from("an operation Git keeps a mark for"),
            format!(
                "run `git -C {quoted_slot} status`, which names it, end it, and run the removal again"
            ),
        ),
    };
}

/// What:
///  The sentence one refusal prints where the worktree at the slot is not proven clean,
///  naming what the proof found and the ways through it,
///  for the route that prints it and for a control that reads what a person meets
///  in the state it built.
/// Why:
///  Git's own removal runs its cleanliness proof only while the count is zero
///  (`builtin/worktree.c:1464` at Git `v2.56.1`),
///  and this route reaches the whole clone before Git does,
///  so without this reading a `git worktree remove` would destroy a clone,
///  and the files a person never committed would go with it.
///  The coordinator's pick of 2026-11-28,
///  with the owner's veto open,
///  is Git's own gradation:
///  no force refuses and names `--force`,
///  and one force passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = aWorktreesCleanlinessSentence('one', refusal);
/// ```
pub(crate) fn a_worktrees_cleanliness_sentence(
    slot: &str,
    refusal: &CleanRefusal,
) -> String {
    let (found, way): (String, String) =
        what_the_proof_found(slot, refusal.kind, refusal.reason.as_str());
    let operand_slot: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(slot.as_bytes());
    return format!(
        "`git worktree remove` is refused: {found}, and this removal destroys the clone and every file in it. Nothing was removed and Git did not run. Ways forward: {way}, or run `git worktree remove --force {operand_slot}`, which deletes the worktree with whatever this refusal named: one force passes this refusal."
    );
}

#[cfg(test)]
#[path = "a_worktrees_cleanliness_sentence_tests.rs"]
mod tests;
