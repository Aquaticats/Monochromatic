//! What:
//!  The answers a held commit's settlement gives without moving the branch:
//!  a commit that stays kept under its side reference,
//!  with the command that takes it,
//!  and a record whose batch has no intent left.
//! Why:
//!  Both places that leave a commit of a detached HEAD where it is say the same words,
//!  and a kill between the end of a batch and the removal of its record leaves a record
//!  whose answer the branch alone decides.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const kept = staysKept(held, because);
//! const settled = afterASettledBatch(git, held);
//! ```

use crate::the_background_commit_helper::landing_commits::held_commit_replay::value_now;
use crate::the_background_commit_helper::landing_commits::held_commit_replay_reads::refusal_before_a_carry;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::is_zero_object;
use crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled;
use crate::the_background_commit_helper::landing_commits::held_commit_settle_the_intent_of_a_batch::{
    finished_intent_of,
    finished_of,
    landed_below,
};
use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::forget;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;

/// What:
///  The answer for a branch that moved past a held commit,
///  when the commit cannot be carried and needs no index lock to say so.
/// Why:
///  A settlement that only refuses to carry the commit owes no index update,
///  so taking the index lock for it would keep another command out while this one only reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settled = refusalBeforeTheLock(git, held, intent, current); // undefined when the settlement must go on
/// ```
pub(super) fn refusal_before_the_lock(
    git: &GitContext,
    held: &Held,
    intent: &Intent,
    current: &str,
) -> Option<Settled> {
    let unborn: bool = current.is_empty() && is_zero_object(intent.old.as_str());
    if current == intent.old || unborn {
        return None;
    }
    let landed: bool = landed_below(git, held, intent, current);
    if let Some(because) = detached_kept(git, held, intent, current, landed) {
        return Some(stays_kept(held, because.as_str()));
    }
    if !landed && let Some(because) = refusal_before_a_carry(git, held, current) {
        return Some(Settled::Cannot {
            commit: held.new.clone(),
            because,
        });
    }
    return None;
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

/// A commit record's intent.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;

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
