//! What:
//!  What becomes of the record of a saved merge after an attempt:
//!  pointed at the new merge commit,
//!  or handed back to recovery with its owner told.
//! Why:
//!  Recovery reads only the record,
//!  so this is how the attempt reaches it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! rewriteTheRecord(session, place, intent, sideRef, made); tellThatItWasNotMade(place, intent, why, out);
//! ```

/// What:
///  The line that says which saved merges may be tried,
///  the record,
///  its two ways to be written and the lock look.
/// Why:
///  The records are the only list of what waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listMergeIntents, parseMergeIntent, replaceMergeIntent, ownerLiveness } from './journal';
/// ```
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    MergeIntent,
    replace_merge_intent,
    waiting_marker,
};
/// The notice the worktree of the merged branch hears.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::notices_of_saved_merges_not_made_again::{
    TheWait,
    UnmadeMerge,
    leave_the_notice,
    the_wait_of,
    waiting_saved_merge_line,
};
/// Keeping one commit on a name of the wrapper's own.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_keep_a_saved_merge_on_a_side_ref::keep_on_a_side_ref;
/// Running Git in the worktree,
/// and its merge configuration.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::{
    Session,
};
/// The debug line.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// Writing the lines this prints.
use std::io::Write;
/// What:
///  The items of the sibling file.
/// Why:
///  This step is made of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WhereTheSavedMergesAre, Attempt, answer, short } from './saved_merge_made_again_questions';
/// ```
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_questions::{
    WhereTheSavedMergesAre,
    Attempt,
    answer,
    short,
};

/// What:
///  Keep the new merge commit on a side ref,
///  point the record at it,
///  and delete the old side ref.
/// Why:
///  In this order a kill leaves a record whose commit a ref keeps at every instruction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rewriteTheRecord(session, place, intent, oldSideRef, [head, merged, report]): Attempt;
/// ```
pub(super) fn rewrite_the_record(
    session: &Session,
    place: &WhereTheSavedMergesAre<'_>,
    record: &std::path::Path,
    intent: &MergeIntent,
    old_side_ref: &str,
    made: (String, String, String),
    typed_commit: &str,
    branch_moved_note: &str,
) -> Attempt {
    let (head, merged, report): (String, String, String) = made;
    let Some(side_ref) = keep_on_a_side_ref(session, merged.as_str()) else {
        return Attempt::Not(String::from(
            "no side reference could keep the new merge commit",
        ));
    };
    let again: MergeIntent = MergeIntent {
        old_oid: head,
        new_oid: merged.clone(),
        side_ref: Some(side_ref.clone()),
        ..intent.clone()
    };
    if let Err(error) = replace_merge_intent(place.git_dir, &again) {
        if error.kind() == std::io::ErrorKind::NotFound {
            let _dropped = answer(
                session,
                &[
                    "update-ref",
                    "-d",
                    "--no-deref",
                    side_ref.as_str(),
                    merged.as_str(),
                ],
            );
            return Attempt::Leave;
        }
        return Attempt::Not(format!("its record could not be rewritten ({error})"));
    }
    let _waiting: Result<(), _> = std::fs::remove_file(waiting_marker(record));
    // What: `update-ref -d` with the commit the ref is expected to hold.
    // Why:  a ref another command repointed is not deleted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // git(['update-ref', '-d', '--no-deref', oldSideRef, intent.newOid]);
    // ```
    if !matches!(
        answer(
            session,
            &[
                "update-ref",
                "-d",
                "--no-deref",
                old_side_ref,
                intent.new_oid.as_str(),
            ],
        ),
        Ok(Some(_))
    ) {
        debug(
            "savedMergeMadeAgain",
            format!("the earlier side ref {old_side_ref} was not deleted").as_str(),
        );
    }
    let typed: &str = short(intent.typed_ref.as_deref().unwrap_or(""));
    let target: &str = short(intent.target_ref.as_deref().unwrap_or("HEAD"));
    if intent.saved_behind_index_lock {
        let typed_short: String = if typed.is_empty() {
            let pulled: String = match session.text(&["rev-parse", "--short", typed_commit]) {
                Ok(found) => found,
                Err(_error) => String::from(typed_commit),
            };
            format!("the pulled commit {pulled} merges cleanly")
        } else {
            format!("{typed} at the commit {typed_commit} that was typed merges cleanly")
        };
        return Attempt::Made(format!(
            "monochromatic-git-policy-cli: the merge saved on {old_side_ref} was made again: {target} has moved since it was saved, \
             and {typed_short} into what {target} now holds. {branch_moved_note}The new merge commit {merged} is kept on {side_ref}, and the \
             merge commit saved earlier ({saved}) is named by nothing any more, so a collection may drop it.\n{report}",
            saved = intent.new_oid
        ));
    }
    return Attempt::Made(format!(
        "monochromatic-git-policy-cli: the merge saved on {old_side_ref} was made again: {target} has moved since it was saved, \
         and {typed} merges cleanly into what {target} now holds. The new merge commit {merged} is kept on {side_ref}, and the \
         merge commit saved earlier ({saved}) is named by nothing any more, so a collection may drop it.\n{report}",
        saved = intent.new_oid
    ));
}

/// What:
///  Take the typed name off a record that is not going to be made again.
/// Why:
///  Recovery keeps a moved record that still names what was typed,
///  for this pass to make again,
///  because a target can move again between this pass and recovery.
///  A record without the name is one recovery ends,
///  as it ends a saved merge that cannot land.
///  A rewrite that fails leaves the name,
///  and the next command decides again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const returnToRecovery = (place, intent) => replaceMergeIntent(place.gitDir, { ...intent, typedRef: undefined });
/// ```
pub(super) fn return_to_recovery(
    place: &WhereTheSavedMergesAre<'_>,
    intent: &MergeIntent,
) {
    // What: `..intent.clone()` copies every other field.
    // Why:  only the name changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = { ...intent, typedRef: undefined };
    // ```
    let ended: MergeIntent = MergeIntent {
        typed_ref: None,
        saved_behind_index_lock: false,
        ..intent.clone()
    };
    if let Err(error) = replace_merge_intent(place.git_dir, &ended) {
        if error.kind() != std::io::ErrorKind::NotFound {
            debug(
                "savedMergeMadeAgain",
                format!("the record could not be rewritten: {error}").as_str(),
            );
        }
    } else {
        let path: std::path::PathBuf =
            crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::intent_path(
                place.git_dir,
                intent.owner.transaction_id.as_str(),
            );
        let _waiting: Result<(), _> = std::fs::remove_file(waiting_marker(path.as_path()));
    }
}

/// What:
///  Say once that a saved merge waits for a cause that may go away,
///  and leave its record for the next command.
/// Why:
///  The record stays so the next command tries again,
///  and the line is written to a marker beside the record so every command does not repeat it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tellThatItWaits(place, record, intent, wait, out): void;
/// ```
pub(super) fn tell_that_it_waits<W: Write + ?Sized>(
    record: &std::path::Path,
    intent: &MergeIntent,
    wait: &TheWait,
    say_each_command: bool,
    out: &mut W,
) {
    let marker: std::path::PathBuf = waiting_marker(record);
    let earlier: Option<TheWait> = the_wait_of(record);
    let already_said: bool = match earlier.as_ref() {
        Some(told) => told.why == wait.why,
        None => false,
    };
    if earlier.as_ref() != Some(wait)
        && let Err(error) = std::fs::write(marker.as_path(), wait.as_text())
    {
        debug(
            "savedMergeMadeAgain",
            format!(
                "the wait marker {} could not be written: {error}",
                marker.display()
            )
            .as_str(),
        );
    }
    if already_said && !say_each_command {
        return;
    }
    let line: String = waiting_saved_merge_line(intent, wait.why.as_str());
    let _noted = out.write_all(line.as_bytes());
}

/// What:
///  Say to this command that a saved merge was not made again,
///  and leave the same words for the merged branch.
/// Why:
///  The command that tried may belong to another session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tellThatItWasNotMade(place, intent, why, out): void;
/// ```
pub(super) fn tell_that_it_was_not_made<W: Write + ?Sized>(
    place: &WhereTheSavedMergesAre<'_>,
    intent: &MergeIntent,
    why: &str,
    out: &mut W,
) {
    return_to_recovery(place, intent);
    let source: &str = intent.typed_ref.as_deref().unwrap_or_default();
    let target: &str = intent.target_ref.as_deref().unwrap_or_default();
    let line: String = format!(
        "monochromatic-git-policy-cli: the merge of {typed} into {branch}, saved for a later command, was not made again after \
         {branch} moved: {why}. It is not in {branch}. To land it, merge {branch} into {typed} in the worktree of {typed}, settle \
         what stands in the way, commit, and run `git merge -- {typed}` in the worktree of {branch} again.\n",
        typed = short(source),
        branch = short(target)
    );
    let _noted = out.write_all(line.as_bytes());
    let notice: UnmadeMerge<'_> = UnmadeMerge {
        source,
        target,
        line: line.as_str(),
    };
    // A source that is no local branch has no worktree that could ever read the notice.
    if !source.starts_with("refs/heads/") {
        return;
    }
    if let Err(error) = leave_the_notice(
        place.common_dir,
        intent.owner.transaction_id.as_str(),
        &notice,
    ) {
        let _warned = writeln!(
            out,
            "monochromatic-git-policy-cli: warning: that could not be left for the worktree of {} ({error}); tell its owner.",
            short(source)
        );
    }
}
