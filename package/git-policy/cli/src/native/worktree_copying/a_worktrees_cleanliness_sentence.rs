//! What:
//!  The sentence one `git worktree remove` of a slot a whole managed clone is
//!  bound to prints when the worktree at that slot is not proven clean.
//! Why:
//!  Git's own removal runs its cleanliness proof only while the count is zero
//!  (`builtin/worktree.c:1464` at Git `v2.56.1`),
//!  and this route reaches the whole clone before Git does,
//!  so without this reading a `git worktree remove` would destroy a clone with
//!  files a person never committed.
//!  The coordinator's pick of 2026-11-28,
//!  with the owner's veto open,
//!  is Git's own gradation:
//!  no force refuses and names `--force`,
//!  and one force passes.
//!  The sentence lives beside the other refusals of the same command and apart
//!  from them, as they live apart from the decision that chooses them, because
//!  that decision stays under the linter's line bound.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sentence = aWorktreesCleanlinessSentence('one', refusal);
//! ```

use crate::worktree_clean::CleanRefusal;

/// What:
///  The sentence one refusal prints where the worktree at the slot is not proven
///  clean,
///  naming what the proof found and the ways through it.
/// Why:
///  Git's own removal runs its cleanliness proof only while the count is zero
///  (`builtin/worktree.c:1464` at Git `v2.56.1`),
///  and this route reaches the whole clone before Git does,
///  so without this reading a `git worktree remove` would destroy a clone with
///  files a person never committed.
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
pub(super) fn a_worktrees_cleanliness_sentence(
    slot: &str,
    refusal: &CleanRefusal,
) -> String {
    let reason: &str = refusal.reason.as_str();
    return format!(
        "`git worktree remove` is refused: the worktree at the slot `{slot}` holds modified or untracked files ({reason}), and this removal destroys the clone and every file in it. Nothing was removed and Git did not run. Ways forward: commit or discard the changes and run the removal again, or run `git worktree remove --force {slot}`, which is Git's own spelling for deleting a worktree holding changes: one force passes this refusal."
    );
}

#[cfg(test)]
#[path = "a_worktrees_cleanliness_sentence_tests.rs"]
mod tests;
