//! What:
//!  Moving the branch of a held commit once nothing stands in the way,
//!  and finishing what a landing owes after the move.
//! Why:
//!  The owner chose "Make it,
//! hold until lock goes" (2026-11-09):
//!  the commit is written and kept,
//!  the command exits `0`,
//!  and the next command that finds the lock gone moves the branch.
//!  What it finds is the batch's intent,
//!  written before the branch write that a lock held off,
//!  and the record of the hold beside it (`held_commit_record.rs`).
//!  The branch may have moved while the lock stood,
//!  and no client is left to prepare the commit again,
//!  so the change of the batch is carried onto the branch as it is
//!  (`held_commit_replay.rs`),
//!  which is the rule a commit that lands on a branch another session moved follows
//!  (`doc/decision/cli-git-concurrent-commits.md`).
//!  Every step is one compare-and-swap or the finish the recovery already makes,
//!  so a kill at any instruction leaves a state the next command settles again:
//!  the branch moves only from the value it was read at,
//!  and the index update is recorded before it is installed.
//!  Nothing here removes a lock:
//!  the proof that would allow it is the landing's own
//!  (`stale_ref_locks.rs`),
//!  and a command that merely resumes work never removes one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const [held, settled] of await settleHeldCommits(gitDir, clearing)) console.error(lineOf(held, settled));
//! ```
//!
//! The files beside this one hold what it reads and writes,
//! in the order it uses them:
//! `held_commit_settle_the_intent_of_a_batch.rs`,
//! `held_commit_settle_what_stands_in_the_way.rs`,
//! `held_commit_settle_carrying_the_change.rs`
//! and `held_commit_settle_what_the_move_owes.rs`;
//! this file holds the settlement that runs them in order.

use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::lock_path_of;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::{
    Held,
    forget,
    list,
};
use crate::the_background_commit_helper::landing_commits::held_commit_replay::value_now;
use crate::the_background_commit_helper::landing_commits::held_commit_settle_carrying_the_change::carry;
use crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled;
use crate::the_background_commit_helper::landing_commits::held_commit_settle_the_intent_of_a_batch::{
    finished_of,
    intent_of,
    landed_below,
};
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle_what_stands_in_the_way::{
    Clearing,
    locks_now,
};
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle_what_stands_in_the_way::readiness;
use crate::the_background_commit_helper::landing_commits::held_commit_settle_what_the_move_owes::{
    finish,
    finish_a_moved_branch,
    index_lock_of,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::path::{
    Path,
    PathBuf,
};

/// How many times the settlement reads the branch again when another writer moved it.
const ATTEMPTS: usize = 3;

/// What:
///  The answer for a commit that stays kept under its side reference,
///  with the command that takes it.
/// Why:
///   Both places that leave a commit of a detached HEAD where it is say the same words.
///  The command names the commit by its object id,
///  so it holds no word a person typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return { cannot: `${because}; the commit stays kept at ${keptReference(held.seq)} and git cherry-pick ${held.new} takes it` };
/// ```
fn stays_kept(
    held: &Held,
    because: &str,
) -> Settled {
    return Settled::Cannot {
        commit: held.new.clone(),
        because: format!(
            "{because}; the commit stays kept at `{}` and `git cherry-pick {}` takes it",
            crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::held_commit_settle_move::kept_reference(held.seq),
            held.new
        ),
    };
}

/// What:
///  What a record whose batch has no intent left stands for.
/// Why:
///   A kill between the end of a batch and the removal of its record leaves one,
///  and the branch says whether the commit is on it.
///  The branch can hold the commit the batch started with,
///  and it can hold the commit a settlement made from it on a branch that moved:
///  the batch's finished record names that one,
///  and a comparison that read only the first would say for ever that the batch ended without landing
///  (`carry`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// current === held.new ? (rm(record), { alreadyThere: held.new }) : done && isAncestor(done.new, current) ? (rm(record), { alreadyThere: done.new }) : { cannot: 'the batch of this record ended without landing its commit' }
/// ```
fn after_a_settled_batch(
    git: &GitContext,
    held: &Held,
) -> Settled {
    let Some(current) = value_now(git, held) else {
        return Settled::Cannot {
            commit: held.new.clone(),
            because: String::from("Git gave no answer about the branch"),
        };
    };
    if current == held.new {
        forget(held.git_dir.as_path(), held.seq);
        return Settled::AlreadyThere {
            commit: held.new.clone(),
        };
    }
    if let Some(done) = finished_of(held)
        && landed_below(git, held, &done, current.as_str())
    {
        forget(held.git_dir.as_path(), held.seq);
        return Settled::AlreadyThere {
            commit: done.new,
        };
    }
    return Settled::Cannot {
        commit: held.new.clone(),
        because: String::from("the batch of this record ended without landing its commit"),
    };
}

/// What:
///  Settles one held commit:
///  looks at the locks,
///  moves the branch or carries the change onto it,
///  and finishes what the move owes.
/// Why:
///  Each outcome is a sentence the person reads
///  (`held_commit_words.rs`),
///  and every path that cannot finish leaves the record where it is,
///  so the next command tries again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (locksStand()) return { waitsFor: locks }; const current = revParse(); ...
/// ```
pub fn one(
    git: &GitContext,
    held: &Held,
    clearing: Clearing,
) -> Settled {
    let acting: GitContext = context_of(git, held);
    return one_for(&acting, held, clearing);
}

/// What:
///  The Git context every start of a settlement runs in:
///  the caller's,
///  with the repository the record names after whatever its own options wrote.
/// Why:
///  A Git directory beside the work tree is found only when it is named,
///  and the record's absolute paths must win over an earlier relative option
///  (`repository_selection.rs`,
///  `of_paths`):
///  Git reads the last of two `--git-dir` options
///  (measured on 2026-11-10 with 2.56.0,
///  `git --git-dir=a --git-dir=b rev-parse --absolute-git-dir` answers `b`,
///  and the same line the other way round answers `a`),
///  so the record's selection goes after the caller's own.
///  The caller's own options stay in front,
///  so a plain layout keeps the context it was given and nothing starts Git that would not have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const acting = { ...context, globalPrefix: [...context.globalPrefix, ...ofPaths(held.gitDir, held.repository)] };
/// ```
fn context_of(
    git: &GitContext,
    held: &Held,
) -> GitContext {
    let mut prefix: Vec<std::ffi::OsString> = git.global_prefix.clone();
    prefix.extend(crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::repository_selection::of_paths(
        held.git_dir.as_path(),
        held.repository.as_path(),
    ));
    return GitContext {
        global_prefix: prefix,
        common_dir: Some(held.common_dir.clone()),
        ..git.clone()
    };
}

/// What:
///  The branch value a held record's branch names now.
/// Why:
///   The service asks it before and after an attempt,
///  so a conflict or a state it cannot settle is tried again only when the branch moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// branchValueNow(git, held) // 'a1b2…' | undefined
/// ```
pub(crate) fn branch_value_now(
    git: &GitContext,
    held: &Held,
) -> Option<String> {
    if let Some(name) = held.reference.text()
        && name.starts_with("refs/")
    {
        let hex_length: usize = if held.old.len() == 64 || held.new.len() == 64 {
            64
        } else {
            40
        };
        let refs = crate::reading_what_git_saved_on_disk::reading_branches_tags_and_markers::refs_in_files::Refs::new(
            held.common_dir.as_path(),
            hex_length,
        );
        match refs.lookup(name) {
            crate::reading_what_git_saved_on_disk::reading_branches_tags_and_markers::refs_in_files::Lookup::Found(
                crate::reading_what_git_saved_on_disk::reading_branches_tags_and_markers::refs_in_files::RefValue::Direct(value),
            ) => return Some(value),
            crate::reading_what_git_saved_on_disk::reading_branches_tags_and_markers::refs_in_files::Lookup::Missing => {
                return Some(String::new());
            }
            crate::reading_what_git_saved_on_disk::reading_branches_tags_and_markers::refs_in_files::Lookup::Found(_)
            | crate::reading_what_git_saved_on_disk::reading_branches_tags_and_markers::refs_in_files::Lookup::Unsure => {}
        }
    }
    let acting: GitContext = context_of(git, held);
    return value_now(&acting, held);
}

/// What:
///  `one` over a context that already names the record's repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// oneFor(acting, held, clearing)
/// ```
fn one_for(
    git: &GitContext,
    held: &Held,
    clearing: Clearing,
) -> Settled {
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::note("held-settlement-started");
    if let Err(locks) = readiness(held, clearing) {
        return Settled::WaitsForLocks(locks);
    }
    let mut intent: Intent = match intent_of(held) {
        Ok(Some(found)) => found,
        Ok(None) => return after_a_settled_batch(git, held),
        Err(because) => {
            return Settled::Cannot {
                commit: held.new.clone(),
                because,
            };
        }
    };
    // A control stops a second settlement that already passed the readiness look, before it takes the index lock.
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach("held-after-readiness");
    // The entries are installed under Git's index lock, taken before the branch moves and before the index file is recorded, so
    //  nothing can stage between that look and the installation (`index_lock_of`).
    let mut lock: Option<crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::holding_the_lock_after_it_is_placed::IndexLock> =
        index_lock_of(held, &intent);
    // A control lets a settlement go on without the lock here, as one of an earlier release does.
    if lock.is_none() && !crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::fails("held-waits-for-the-index-lock") {
        // Another program took the index lock since the readiness look. The branch and the index move together or not
        //  at all: a branch that moved alone would show the person their own commit as a staged change back.
        let index_lock: PathBuf = lock_path_of(intent.index.as_path());
        if index_lock.symlink_metadata().is_ok() {
            return Settled::WaitsForLocks(vec![index_lock]);
        }
        // It went again meanwhile, so it is asked for once more.
        lock = index_lock_of(held, &intent);
    }
    // A control settles the same record from inside this instant, which is where two commands that read the record and
    //  decide at once are (`held_commit_settle_tests.rs`).
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach("held-before-a-settlement-decides");
    // Whether this settlement lost the branch write to another settlement: the winner still owns the batch's records.
    let mut another_settlement_won: bool = false;
    for _attempt in 0..ATTEMPTS {
        let Some(current) = value_now(git, held) else {
            return Settled::Cannot {
                commit: held.new.clone(),
                because: String::from("Git gave no answer about the branch"),
            };
        };
        // Another settlement of this same record can carry the change onto the branch and rewrite the batch's record while
        //  this one reads the branch, so the record on disk is the newer one: deciding from the value read before it would
        //  put the change on the branch a second time (`carry`).
        intent = match intent_of(held) {
            Ok(Some(found)) => found,
            Ok(None) => return after_a_settled_batch(git, held),
            Err(because) => {
                return Settled::Cannot {
                    commit: held.new.clone(),
                    because,
                };
            }
        };
        // A commit made on a detached HEAD belongs to that detached HEAD: a worktree switched to a branch or detached elsewhere
        //  meanwhile leaves it kept under its side reference, named with how to take it.
        if held.reference.is_head()
            && let Some(because) = crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::held_commit_settle_move::detached_head_refusal(
                git,
                held,
                current.as_str(),
                intent.old.as_str(),
            )
            && !landed_below(git, held, &intent, current.as_str())
        {
            return stays_kept(held, because.as_str());
        }
        if landed_below(git, held, &intent, current.as_str()) {
            // A settlement that lost the branch write to another settlement leaves the records the winner still needs alone
            //  and answers that the commit is there already.
            if another_settlement_won {
                return Settled::AlreadyThere {
                    commit: current,
                };
            }
            return finish_a_moved_branch(git, held, &intent, current.as_str(), lock.take());
        }
        let unborn: bool = current.is_empty()
            && crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::is_zero_object(
                intent.old.as_str(),
            );
        let (written, commit): (Intent, String) = if current == intent.old || unborn {
            (intent.clone(), intent.new.clone())
        } else {
            match carry(git, held, &intent, current.as_str()) {
                Ok(found) => found,
                Err(Settled::AlreadyThere {
                    commit,
                }) if !another_settlement_won => {
                    // The change is already the tip's tree: count the commit as there already, finish the index update, and
                    //  remove the record.
                    let mut settled_intent: Intent = intent.clone();
                    settled_intent.new = commit.clone();
                    settled_intent.commits = Vec::new();
                    let waits: bool = finish(git, held, &settled_intent, lock.take());
                    forget(held.git_dir.as_path(), held.seq);
                    let _ = waits;
                    return Settled::AlreadyThere {
                        commit,
                    };
                }
                Err(settled) => return settled,
            }
        };
        // A control settles the same record from inside this instant, between the read of the branch and the write.
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach("held-before-the-branch-write");
        match crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::held_commit_settle_move::move_the_branch(
            git,
            held,
            &written,
            commit.as_str(),
            current.as_str(),
        ) {
            Ok(true) => {
                // A control ends the service here, after the move and before the record goes.
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach("held-after-the-branch-move");
                let waits: bool = finish(git, held, &written, lock.take());
                forget(held.git_dir.as_path(), held.seq);
                return if waits {
                    Settled::LandedTheIndexWaits {
                        commit,
                    }
                } else {
                    Settled::Landed {
                        commit,
                    }
                };
            }
            // The branch moved between the read and the write: read it and decide again.
            //  The record this round wrote is read back by the next one, so the decision is made from the branch and the record
            //  as they are then, and the witness recorded under the lock describes the index that is about to be read again;
            //  nothing was staged meanwhile because the lock is still held.
            Ok(false) => {
                let locks: Vec<PathBuf> = locks_now(held);
                let now: Option<String> = value_now(git, held);
                if now.as_deref() != Some(current.as_str()) {
                    another_settlement_won = true;
                    continue;
                }
                if !locks.is_empty() {
                    return Settled::WaitsForLocks(locks);
                }
                continue;
            }
            Err(said) => {
                if held.reference.is_head()
                    && let Some(because) = crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::held_commit_settle_move::detached_head_refusal(
                        git,
                        held,
                        current.as_str(),
                        intent.old.as_str(),
                    )
                {
                    return stays_kept(held, because.as_str());
                }
                let locks: Vec<PathBuf> = locks_now(held);
                if !locks.is_empty() {
                    return Settled::WaitsForLocks(locks);
                }
                let now: Option<String> = value_now(git, held);
                if now.as_deref() != Some(current.as_str()) {
                    let moved: String = now.unwrap_or_else(|| return current.clone());
                    let holds: bool = landed_below(git, held, &written, moved.as_str())
                        || landed_below(git, held, &intent, moved.as_str());
                    if holds && another_settlement_won {
                        return Settled::AlreadyThere {
                            commit: moved,
                        };
                    }
                    if holds {
                        return finish_a_moved_branch(
                            git,
                            held,
                            &written,
                            moved.as_str(),
                            lock.take(),
                        );
                    }
                    continue;
                }
                return Settled::Cannot {
                    commit,
                    because: format!(
                        "Git refused the branch write ({said}), and the settlement waits for the next command"
                    ),
                };
            }
        }
    }
    return Settled::Cannot {
        commit: intent.new.clone(),
        because: String::from("the branch kept moving while its write was being made"),
    };
}

/// What:
///  Every held commit of one worktree,
///  settled in the order their batches were made,
///  with what became of each.
/// Why:
///  Two held commits on one branch are settled in order,
///  so the second one is carried onto the branch the first one moved,
///  which is the order the commits were prepared in.
///  While an earlier one waits for a lock,
///  a later one of the same branch waits with it,
///  also when the lock goes between the two.
///  A record that cannot be read is kept and named,
///  never removed:
///  it names a commit only the side reference holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const held of await list(gitDir)) results.push([held, settleOne(held, clearing)]);
/// ```
pub fn all(
    git: &GitContext,
    git_dir: &Path,
    clearing: Clearing,
) -> (Vec<(Held, Settled)>, Vec<PathBuf>) {
    return all_skipping(git, git_dir, clearing, None);
}

/// What:
///  `all`,
///  leaving one batch number out,
///  which an amend of that held commit replaces.
/// Why:
///  A commit that supersedes a held commit must not land the old one first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// allSkipping(git, gitDir, clearing, skipSeq)
/// ```
pub(crate) fn all_skipping(
    git: &GitContext,
    git_dir: &Path,
    clearing: Clearing,
    skip_seq: Option<u64>,
) -> (Vec<(Held, Settled)>, Vec<PathBuf>) {
    let (held_records, damaged) = list(git_dir);
    let mut settled: Vec<(Held, Settled)> = Vec::new();
    for held in held_records {
        if skip_seq == Some(held.seq) {
            continue;
        }
        // A control lets a lock go here, between two records.
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach("held-one-more-record-is-settled");
        // An earlier commit of the same branch that waits keeps this one behind it: landing this one now would put it
        //  before a commit that was made earlier.
        let ahead: Option<Vec<PathBuf>> = settled.iter().find_map(|(earlier, outcome)| {
            return match outcome {
                Settled::WaitsForLocks(locks)
                    if earlier.reference.bytes() == held.reference.bytes() =>
                {
                    Some(locks.clone())
                }
                _ => None,
            };
        });
        let outcome: Settled = match ahead {
            Some(locks) => Settled::WaitsForLocks(locks),
            None => one(git, &held, clearing),
        };
        settled.push((held, outcome));
    }
    return (settled, damaged);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "held_commit_settle_tests.rs"]
mod tests;
