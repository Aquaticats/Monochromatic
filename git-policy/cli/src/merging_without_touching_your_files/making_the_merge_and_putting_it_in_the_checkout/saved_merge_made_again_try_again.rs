//! What:
//!  The reading steps of one attempt to make a saved merge again on a moved target:
//!  whether the record is one this pass may try,
//!  what it reads of the branch,
//!  the side ref and the head,
//!  the saved merge already in the branch,
//!  the commit that was typed,
//!  and the commit the merge is made again from.
//! Why:
//!  The pass that lists records and calls this attempt stays inside the package's code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const attempt = tryAgainReading(place, session, record, intent, out);
//! ```

/// The line that says which saved merges may be tried,
/// and the claim on a record.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    MergeIntent,
    owner_liveness,
    remove_merge_intent,
    waiting_marker,
};
/// Whether an install of this record is being put back and must be finished first.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::put_back_marker_exists;
/// Whether recovery may write the index now.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_index_lock::may_write;
/// Running Git in the worktree.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// Whether a merge another command left open stands in this checkout.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_a_merge_that_is_open::a_merge_is_open_in;
/// Whether the owner of a record still runs.
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::OwnerLiveness;
/// The debug line.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// What the steps of making a saved merge again share.
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_questions::{
    Attempt,
    GitStartFailure,
    WhereTheSavedMergesAre,
    answer,
    is_behind,
    short,
};
/// The merge commit of a saved merge worked out again.
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_commit::commit_the_merge;
/// What becomes of the record of a saved merge after an attempt.
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_record::rewrite_the_record;
/// The captured work with the head commit's bytes removed.
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_capture::capture_without_head_bytes;
/// The wait marker of a saved merge.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::notices_of_saved_merges_not_made_again::the_wait_of;
/// Writing the lines this prints.
use std::io::Write;
/// Borrowed filesystem paths.
use std::path::Path;

/// What:
///  Make one record's merge again where it is a saved merge whose target only moved forward.
/// Why:
///  A record is left alone unless recovery would otherwise end it for the moved target,
///  and left waiting while the index is held or another merge is open.
///  Nothing of the checkout is written here:
///  the new merge is an object,
///  a side ref and the rewritten record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tryAgain(place, session, record, intent, out): Attempt;
/// ```
pub(super) fn try_again<W: Write + ?Sized>(
    place: &WhereTheSavedMergesAre<'_>,
    session: &Session,
    record: &Path,
    intent: &MergeIntent,
    out: &mut W,
) -> Attempt {
    return match try_again_reading(place, session, record, intent, out) {
        Ok(attempt) => attempt,
        Err(failure) => Attempt::Wait(format!("a Git process could not start: {}", failure.why)),
    };
}

/// What:
///  The reading steps of one attempt,
///  with a Git process that could not start handed to the caller as a wait.
/// Why:
///  A Git that cannot start ends no saved merge:
///  the record stays and the next command tries again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tryAgainReading(place, session, record, intent, out): Attempt; // throws GitStartFailure
/// ```
pub(super) fn try_again_reading<W: Write + ?Sized>(
    place: &WhereTheSavedMergesAre<'_>,
    session: &Session,
    record: &Path,
    intent: &MergeIntent,
    out: &mut W,
) -> Result<Attempt, GitStartFailure> {
    // What: a record whose putting back was cut is finished by recovery before its merge is made again.
    // Why:  making it again first reads the old merge's leftover files as the person's uncommitted changes and leaves
    //       the putting back unfinished.
    if put_back_marker_exists(record) {
        return Ok(Attempt::Leave);
    }
    // What: a tuple of the three fields a saved merge has, matched at once.
    // Why:  a record without all three, or a parked one, is recovery's alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!sideRef || !typedRef || !targetRef || conflictPaths) return { kind: 'leave' };
    // ```
    let (Some(side_ref), Some(target)) = (intent.side_ref.as_deref(), intent.target_ref.as_deref())
    else {
        return Ok(Attempt::Leave);
    };
    let typed: &str = match intent.typed_ref.as_deref() {
        Some(found) => found,
        // A pull saved behind a held commit keeps the commit that was typed as the saved merge's second parent.
        None if intent.saved_behind_index_lock => "",
        None => return Ok(Attempt::Leave),
    };
    if intent.conflict_paths.is_some()
        || intent.repository_root.as_path() != place.root
        || !matches!(owner_liveness(intent, record), Ok(OwnerLiveness::Dead))
    {
        return Ok(Attempt::Leave);
    }
    let checked_out: Option<String> = answer(session, &["symbolic-ref", "--quiet", "HEAD"])?;
    if checked_out.as_deref() != Some(target) {
        return Ok(Attempt::Leave);
    }
    // What: the side ref is gone, so the person gave the saved merge up with the printed command.
    // Why:  the record and its wait marker go and nothing is made again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (await resolve(sideRef) === undefined) { removeRecord(record); return leave; }
    // ```
    let saved_at: String = match crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_questions::look_up_name(session, side_ref)? {
        crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_questions::NameLookup::Here(oid) => oid,
        crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_questions::NameLookup::Missing => {
            if waiting_marker(record).exists() {
                let _removed: Result<(), _> = remove_merge_intent(record);
                let _marker: Result<(), _> = std::fs::remove_file(waiting_marker(record));
            }
            return Ok(Attempt::Leave);
        }
        crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_questions::NameLookup::Unknown => {
            return Ok(Attempt::Leave);
        }
    };
    if saved_at != intent.new_oid {
        return Ok(Attempt::Leave);
    }
    let Some(head) = answer(
        session,
        &["rev-parse", "--verify", "--quiet", "HEAD^{commit}"],
    )?
    else {
        return Ok(Attempt::Leave);
    };
    if head == intent.old_oid {
        // The branch is where the merge was saved on, so recovery finishes it as it is.
        // Recovery passes over a record whose marker says that it waits.
        let _marker: Result<(), _> = std::fs::remove_file(waiting_marker(record));
        return Ok(Attempt::Leave);
    }
    // A merge saved behind a held commit captured the held commit's own bytes as dirty work;
    // after that commit lands only paths that differ from the new head are the person's edits.
    let filtered_capture: Option<crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture> = match intent.carried.as_ref() {
        Some(capture) => capture_without_head_bytes(session, capture, intent.old_oid.as_str(), head.as_str())?,
        None => None,
    };
    let filtered_intent: MergeIntent = MergeIntent {
        carried: filtered_capture,
        ..intent.clone()
    };
    let effective: &MergeIntent = &filtered_intent;
    // What: the branch already holds the saved merge, so the person landed it by hand or it landed earlier.
    // Why:  the record, its wait marker and its side ref go and no line is said.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isAncestor(newOid, head)) { deleteSideRef(sideRef, newOid); removeRecord(record); return leave; }
    // ```
    if head == effective.new_oid {
        return Ok(Attempt::Leave);
    }
    if is_behind(session, effective.new_oid.as_str(), head.as_str())? {
        let deleted: bool = crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_questions::step_succeeded(
            session,
            &[
                "update-ref",
                "-d",
                "--no-deref",
                "--",
                side_ref,
                effective.new_oid.as_str(),
            ],
        )?;
        let gone: bool = if deleted {
            true
        } else {
            matches!(
                crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_questions::look_up_name(session, side_ref)?,
                crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_questions::NameLookup::Missing
            )
        };
        if gone {
            let _removed: Result<(), _> = remove_merge_intent(record);
            let _marker: Result<(), _> = std::fs::remove_file(waiting_marker(record));
        }
        return Ok(Attempt::Leave);
    }
    // What: a record holding the person's captured edits is never made again, and its owner is told so.
    // Why:  those bytes were taken against the target as it was; recovery puts them back and ends the record at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (carried) return isContained(typedRef, head) ? leave : not(...);
    // ```
    if effective.carried.is_some() {
        if typed.is_empty() || is_behind(session, typed, head.as_str())? {
            return Ok(Attempt::Leave);
        }
        return Ok(Attempt::Not(String::from(
            "it was saved over uncommitted changes to files it writes, which only a merge run by hand carries",
        )));
    }
    if a_merge_is_open_in(place.git_dir) || !may_write(place.git_dir, false, out) {
        return Ok(Attempt::Leave);
    }
    // What: the commit the saved merge is made again from.
    // Why:  a merge saved behind a held index lock keeps the commit that was typed, even when the name moved, went or was made anew;
    //       a merge saved beside an open merge resolves the name again.
    let (typed_tip, branch_moved_note): (String, String) = if effective.saved_behind_index_lock {
        let second_parent: String = format!("{}^2", effective.new_oid);
        let Some(commit) = answer(
            session,
            &["rev-parse", "--verify", "--quiet", second_parent.as_str()],
        )?
        else {
            return Ok(Attempt::Not(String::from(
                "the saved merge commit has no second parent to make the merge again from",
            )));
        };
        let moved_note: String = if typed.is_empty() {
            String::new()
        } else {
            match answer(session, &["rev-parse", "--verify", "--quiet", typed])? {
                Some(now) if now == commit => String::new(),
                Some(now) => format!(
                    "{typed_short} has moved on since the merge was typed, to {now}; this merge uses the commit {commit} that was typed. ",
                    typed_short = short(typed)
                ),
                None => format!(
                    "{typed_short} is gone since the merge was typed; this merge uses the commit {commit} that was typed. ",
                    typed_short = short(typed)
                ),
            }
        };
        (commit, moved_note)
    } else {
        let typed_commit: String = format!("{typed}^{{commit}}");
        let Some(tip) = answer(
            session,
            &["rev-parse", "--verify", "--quiet", typed_commit.as_str()],
        )?
        else {
            return Ok(Attempt::Not(format!("{} no longer exists", short(typed))));
        };
        (tip, String::new())
    };
    // What: two commits that conflicted are not worked out again while neither side moved.
    // Why:  working a merge out takes seconds and holds the mark every other merge of the worktree waits for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (theWaitOf(record)?.commits === commits) return { kind: 'waitForACommit', why, commits };
    // ```
    let commits: String = format!("{head} {typed_tip}");
    if let Some(wait) = the_wait_of(record)
        && wait.commits.as_ref() == Some(&commits)
    {
        return Ok(Attempt::WaitForACommit(wait.why, commits));
    }
    // What: a target that already holds the branch gets no second merge.
    // Why:  the person made it by hand, and recovery ends the record as it does today.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isBehind(tip, head)) return { kind: 'leave' };
    // ```
    if is_behind(session, typed_tip.as_str(), head.as_str())? {
        // The branch that was typed may have been set back since, and then nothing but the side ref
        // names the commit that was to be merged: the record ends, the side ref stays, and it is said.
        let saved_second: String = format!("{}^2", effective.new_oid);
        if !is_behind(session, saved_second.as_str(), head.as_str())? {
            return Ok(Attempt::Not(format!(
                "{} was set back to a commit {} already holds, so the commit that was to be merged is in neither",
                short(typed),
                short(target)
            )));
        }
        // The person typed the same merge again in the meantime and it landed: the saved one is done,
        // so no second merge is made and both its record and its side ref go.
        match answer(
            session,
            &[
                "update-ref",
                "-d",
                "--no-deref",
                side_ref,
                effective.new_oid.as_str(),
            ],
        )? {
            Some(_) => {}
            None => return Ok(Attempt::Leave),
        }
        if let Err(error) = remove_merge_intent(record) {
            debug(
                "savedMergeMadeAgain",
                format!(
                    "the record {} could not be removed: {error}",
                    record.display()
                )
                .as_str(),
            );
            return Ok(Attempt::Leave);
        }
        return Ok(Attempt::Leave);
    }
    if !is_behind(session, effective.old_oid.as_str(), head.as_str())? {
        return Ok(Attempt::Not(format!(
            "{} no longer holds the commit it was saved on",
            short(target)
        )));
    }
    if is_behind(session, head.as_str(), typed_tip.as_str())? {
        return Ok(Attempt::Not(format!(
            "{} now holds all of {}, so merging is a fast-forward and no longer the merge commit that was saved",
            short(typed),
            short(target)
        )));
    }
    return match commit_the_merge(
        place,
        session,
        effective,
        (
            head.as_str(),
            typed_tip.as_str(),
            if typed.is_empty() { typed_tip.as_str() } else { typed },
        ),
    ) {
        Ok((merged, report)) => {
            let _reached = crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::reach_transaction_phase(
                crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::Phase::MergeSavedMadeAgainMade,
                None,
            );
            Ok(rewrite_the_record(
                session,
                place,
                record,
                effective,
                side_ref,
                (head, merged, report),
                typed_tip.as_str(),
                branch_moved_note.as_str(),
            ))
        }
        Err(crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_questions::AgainStop::Wait(why)) => {
            Ok(Attempt::Wait(why))
        }
        Err(crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_questions::AgainStop::Conflict(why)) => {
            Ok(Attempt::WaitForACommit(why, commits))
        }
        Err(crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_questions::AgainStop::Not(why)) => {
            Ok(Attempt::Not(why))
        }
    };
}
