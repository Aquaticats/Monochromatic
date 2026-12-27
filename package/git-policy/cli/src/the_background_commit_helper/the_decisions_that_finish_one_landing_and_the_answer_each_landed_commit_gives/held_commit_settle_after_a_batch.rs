//! What:
//!  The answers a settlement gives about a record whose batch has no intent left,
//!  and the answer for a commit that stays kept under its side reference.
//! Why:
//!  Both read the branch as it stands after a landing,
//!  and the settlement uses them in its own answer,
//!  so they stand beside it in this folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const settled = current === held.new ? alreadyThere(held.new) : done && isAncestor(done.new, current) ? alreadyThere(done.new) : staysKept(held, 'the batch ended without landing its commit');
//! ```

/// The held commit's record and its removal.
use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::{
    forget,
};

/// The branch's value now,
/// and whether a commit is below it.
use crate::the_background_commit_helper::landing_commits::held_commit_replay::value_now;
use crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled;
use crate::the_background_commit_helper::landing_commits::held_commit_settle_the_intent_of_a_batch::{
    finished_intent_of,
    finished_of,
    landed_below,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
/// Real Git.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;

/// What:
///  The value a detached HEAD is expected to name:
///  the commit an earlier held batch of this worktree landed when this commit was held behind it,
///  and otherwise the branch value the batch was made for.
/// Why:
///  On a detached HEAD the earlier held batch lands its commit as HEAD itself,
///  so a commit held behind it is at that landed commit and not at the value before both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expected = held.reference.isHead() ? landedOfLastEarlierBatch(held) ?? held.behind.at(-1) ?? intent.old : intent.old
/// ```
pub(super) fn detached_expected(
    held: &Held,
    intent: &Intent,
) -> String {
    if held.reference.is_head() {
        if let Some(sequence) = held.behind_seqs.last()
            && let Some(done) = finished_intent_of(held.journal.as_path(), *sequence)
        {
            return done.new.clone();
        }
        if let Some(landed) = held.behind.last() {
            return landed.clone();
        }
    }
    return intent.old.clone();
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
pub(super) fn context_of(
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
/// What:
///  Why a detached HEAD cannot take this commit now,
///  or nothing when HEAD is still at the old tip or landed commit.
/// Why:
///  A kept earlier record at the same position must not refuse a commit whose HEAD never moved,
///  while a HEAD at another commit still belongs to that other commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = detachedKept(git, held, intent, current, landed)
/// ```
pub(super) fn detached_kept(
    git: &GitContext,
    held: &Held,
    intent: &Intent,
    current: &str,
    landed: bool,
) -> Option<String> {
    if !held.reference.is_head() || landed {
        return None;
    }
    let expected: String = if current == intent.old {
        current.to_string()
    } else {
        detached_expected(held, intent)
    };
    return crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::held_commit_settle_move::detached_head_refusal(
        git,
        held,
        current,
        expected.as_str(),
    );
}

pub(super) fn stays_kept(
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
pub(super) fn after_a_settled_batch(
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
