//! What:
//!  The change of a held batch carried onto the branch as it is now,
//!  and the intent that names the commit the branch will take with it.
//! Why:
//!   The branch of a held commit may have moved while the lock stood,
//!  and no client is left to prepare the commit again,
//!  so the change of the batch is carried onto the branch as it is
//!  (`held_commit_replay.rs`),
//!  which is the rule a commit that lands on a branch another session moved follows
//!  (`doc/decision/cli-git-concurrent-commits.md`).
//!  The replay writes the commits and nothing else;
//!  the branch is moved by the caller,
//!  from the value it read,
//!  so two settlements cannot both move it,
//!  and the rewritten intent is on disk before the move.
//!  It sits in a file of its own because the settlement was over the limit the repository linter enforces
//!  (`monochromatic-lint.config.jsonc`,
//!  `rust/max-lines`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const replayed = carry(git, held, intent, current); // { intent, commit } | settled
//! ```

use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::the_background_commit_helper::landing_commits::held_commit_replay::{
    Replay,
    onto,
};
use crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled;
use crate::the_background_commit_helper::landing_commits::service_journal::write_intent;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// What:
///  Carries the batch onto the branch as it is now,
///  and answers the intent that names the commit the branch will take with it.
/// Why:
///   The replay writes the commits and nothing else;
///  the branch is moved by the caller,
///  from the value it read,
///  so two settlements cannot both move it.
///  The rewritten intent is on disk before the move,
///  so a kill between the two leaves an intent that names the commit this release puts on the branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const replayed = await carryOnto(held, current); if (replayed.kind !== 'replayed') return replayed; await writeIntent({ ...intent, new: last, commits })
/// ```
pub(crate) fn carry(
    git: &GitContext,
    held: &Held,
    intent: &Intent,
    current: &str,
) -> Result<(Intent, String), Settled> {
    return match onto(git, held, current, held.common_dir.as_path()) {
        Replay::Replayed {
            commits,
        } => {
            let Some(last) = commits.last().cloned() else {
                return Err(Settled::Cannot {
                    commit: held.new.clone(),
                    because: String::from("the batch names no commit"),
                });
            };
            let mut written: Intent = intent.clone();
            // The branch this move takes the commit from is the branch as it is now, so the index narrowing compares live
            //  entries with the tree that really held them, and not with the tip before an earlier held commit.
            written.old = current.to_string();
            written.new = last.clone();
            written.commits = commits;
            let mut wanted: Vec<Vec<u8>> = Vec::new();
            for paths in &held.named_paths {
                for path in paths {
                    if !written.paths.contains(path) && !wanted.contains(path) {
                        wanted.push(path.clone());
                    }
                }
            }
            if !wanted.is_empty() {
                let before_entries =
                    crate::what_a_landed_commit_owes_the_index::owed_index_entries::tree_entries(
                        git,
                        held.repository.as_path(),
                        current,
                        wanted.as_slice(),
                    );
                let after_entries =
                    crate::what_a_landed_commit_owes_the_index::owed_index_entries::tree_entries(
                        git,
                        held.repository.as_path(),
                        last.as_str(),
                        wanted.as_slice(),
                    );
                if let (Ok(before), Ok(after)) = (before_entries, after_entries) {
                    for path in wanted {
                        if before.get(&path) != after.get(&path) && !written.paths.contains(&path) {
                            written.paths.push(path);
                        }
                    }
                }
            }
            match write_intent(held.journal.as_path(), &written) {
                Ok(()) => Ok((written, last)),
                // The commits exist and no reference holds them: the side reference still names the commit the batch made,
                //  so the line that says what is kept names that one and says what became of the others.
                Err(error) => Err(Settled::Cannot {
                    commit: held.new.clone(),
                    because: format!(
                        "the record of the batch cannot be written ({error}), so the commit this command made from it onto the branch as it moved is kept by no reference and the next command makes it again"
                    ),
                }),
            }
        }
        Replay::Conflict {
            paths,
        } => Err(Settled::Conflicts {
            commit: held.new.clone(),
            paths,
        }),
        Replay::Cannot {
            because,
        } => Err(Settled::Cannot {
            commit: held.new.clone(),
            because,
        }),
        // The change the batch carried is already the tip's tree, so the commit counts as there already.
        Replay::AlreadyThere => Err(Settled::AlreadyThere {
            commit: current.to_string(),
        }),
    };
}
