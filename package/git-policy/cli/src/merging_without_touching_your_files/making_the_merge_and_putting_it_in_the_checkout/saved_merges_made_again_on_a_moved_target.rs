//! What:
//!  A merge saved for a later command whose target branch another commit moved since:
//!  made again from the name the person typed onto the target as it stands,
//!  before recovery reads the records.
//!  The record is rewritten to the new merge commit,
//!  and recovery then finishes it as it finishes any saved merge.
//!  Where it cannot be made again,
//!  the reason is said and left for the worktree of the merged branch.
//! Why:
//!  Where many sessions commit,
//!  a merge that waits for a lock mostly meets a moved target
//!  (issue 7290).
//!  It is made here and not in recovery because the checks of a first merge live in this folder:
//!  the word-level second pass,
//!  the version rises and the paths the merge may not write.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const made = makeSavedMergesAgain(place, out); await recoverInterruptedMerges(place, gitDir, out);
//! ```

/// What:
///  What a merge command hands its rounds,
///  and the two values built from it here.
/// Why:
///  The entry a round calls takes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { IsolatedMergeInput } from './run_types'; import { ofIdentity, CurrentStepRecord } from './selection';
/// ```
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::IsolatedMergeInput;
/// How a merge step ends when it cannot go on.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::Bail;
/// The recovery a round starts with.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_before_the_merge::recover_dead_merges;
/// The options that select this repository for a command run elsewhere.
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::repository_selection::of_identity;
/// The record of the step a stuck program is in,
/// which a pass run from a merge command has none of.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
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
    list_merge_intents,
    owner_liveness,
    parse_merge_intent,
    remove_merge_intent,
    waiting_marker,
};
/// The mark of a merge that is installing in this worktree.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_install_guard::{
    InstallGuard,
    TakeOutcome,
    take_install_guard,
};
/// Whether recovery may write the index now.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_index_lock::may_write;
/// Running Git in the worktree,
/// and its merge configuration.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::{
    Session,
};
/// Whether a merge another command left open stands in this checkout.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_a_merge_that_is_open::a_merge_is_open_in;
/// Reading a record without following a link,
/// and how much of one is read.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
/// Where Git is and what it answered.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
};
/// Whether the owner of a record still runs.
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    OwnerLiveness,
    TransactionOwner,
    current_transaction_owner,
};
/// A fresh transaction identifier for the pass's own install mark.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// An ISO 8601 time for the pass's own install mark.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
/// The debug line.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// An owned operating system string.
use std::ffi::OsString;
/// Writing the lines this prints.
use std::io::Write;
/// Borrowed and owned filesystem paths.
use std::path::Path;
/// What:
///  The items of the sibling file.
/// Why:
///  This step is made of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WhereTheSavedMergesAre, Attempt, answer, is_behind, short } from './saved_merge_made_again_questions';
/// ```
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_questions::{
    GitStartFailure,
    WhereTheSavedMergesAre,
    Attempt,
    answer,
    is_behind,
    short,
};
/// What:
///  The items of the sibling file.
/// Why:
///  This step is made of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commit_the_merge } from './saved_merge_made_again_commit';
/// ```
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_commit::{
    commit_the_merge,
};
/// What:
///  The items of the sibling file.
/// Why:
///  This step is made of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rewrite_the_record, return_to_recovery, tell_that_it_was_not_made } from './saved_merge_made_again_record';
/// ```
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_record::{
    rewrite_the_record,
    tell_that_it_was_not_made,
    tell_that_it_waits,
};
/// Import why a saved merge waits.
/// What:
///  `TheWait` holds the cause and the two commits the merge was tried with,
///  and `the_wait_of` reads it from the marker beside a record.
/// Why:
///  A merge of the same two commits that conflicted is not worked out again,
///  and this file says each wait with the commits it depends on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type TheWait, theWaitOf } from '../the_record/notices_of_saved_merges_not_made_again';
/// ```
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::notices_of_saved_merges_not_made_again::{
    TheWait,
    the_wait_of,
};

/// What:
///  Make again every saved merge of this worktree whose target has moved,
///  and say whether any was.
/// Why:
///  The caller sweeps landed worktrees after recovery only when a merge was made.
///  A failure to read leaves the records to recovery,
///  which reports it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeSavedMergesAgain(place: Place, out: Write): boolean;
/// ```
pub(crate) fn make_saved_merges_again<W: Write + ?Sized>(
    place: &WhereTheSavedMergesAre<'_>,
    out: &mut W,
) -> bool {
    // What: `let Ok(..) = .. else` binds the records or answers `false`.
    // Why:  recovery reads the same folder next and reports what it cannot read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const records = tryList(gitDir); if (!records) return false;
    // ```
    let Ok(first_look) = list_merge_intents(place.git_dir) else {
        return false;
    };
    if first_look.is_empty() {
        return false;
    }
    // What: the mark that lets one pass run at a time in this worktree.
    // Why:  two passes would read one record, make it again twice and write back a record the other removed.
    let Some(_pass_mark) = take_the_pass_mark(place.git_dir) else {
        return false;
    };
    // What: the records are listed again under the mark, so a record another pass removed is not read.
    // Why:  what the mark holds is the list this pass acts on.
    let Ok(records) = list_merge_intents(place.git_dir) else {
        return false;
    };
    if records.is_empty() {
        return false;
    }
    // What: a session whose Git always runs in this worktree, whatever folder the command was typed in.
    // Why:  `-C` names the folder to Git itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const session = { context: { ...git, globalPrefix: ['-C', root] } };
    // ```
    let session: Session = Session {
        context: GitContext {
            global_prefix: vec![OsString::from("-C"), place.root.as_os_str().to_owned()],
            ..place.git.clone()
        },
    };
    let mut any: bool = false;
    for record in records {
        if !record.exists() {
            continue;
        }
        let Some(intent) = read_record(record.as_path()) else {
            continue;
        };
        // What: `match` on what one record came to.
        // Why:  each ending says something else.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const attempt = tryAgain(place, session, record, intent, out);
        // ```
        match try_again(place, &session, record.as_path(), &intent, out) {
            Attempt::Made(lines) => {
                any = true;
                let _noted = out.write_all(lines.as_bytes());
            }
            Attempt::Wait(why) => {
                tell_that_it_waits(
                    record.as_path(),
                    &intent,
                    &TheWait {
                        why,
                        commits: None,
                    },
                    place.say_wait_each_command,
                    out,
                );
            }
            Attempt::WaitForACommit(why, commits) => {
                tell_that_it_waits(
                    record.as_path(),
                    &intent,
                    &TheWait {
                        why,
                        commits: Some(commits),
                    },
                    place.say_wait_each_command,
                    out,
                );
            }
            Attempt::Not(why) => tell_that_it_was_not_made(place, &intent, why.as_str(), out),
            Attempt::Leave => {}
        }
    }
    return any;
}

/// What:
///  Take the worktree's install mark for one pass over the saved merges,
///  or nothing when another install or pass holds it.
/// Why:
///   The pass rewrites records and makes merge objects,
///  and two passes at once made one saved merge twice and wrote a removed record back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mark = tryTakeInstallGuard(gitDir, newOwner()); if (!mark) return undefined;
/// ```
fn take_the_pass_mark(git_dir: &Path) -> Option<InstallGuard> {
    let Ok(transaction_id) = random_uuid() else {
        return None;
    };
    let Ok(owner): Result<TransactionOwner, _> =
        current_transaction_owner(transaction_id.as_str(), now_iso().as_str())
    else {
        return None;
    };
    return match take_install_guard(git_dir, &owner) {
        Ok(TakeOutcome::Took(guard)) => Some(guard),
        Ok(TakeOutcome::HeldBy(holder_pid)) => {
            debug(
                "savedMergeMadeAgain",
                format!("process {holder_pid} holds the install mark, so no saved merge is made again here").as_str(),
            );
            None
        }
        Err(error) => {
            debug(
                "savedMergeMadeAgain",
                format!("the install mark could not be taken: {}", error.0).as_str(),
            );
            None
        }
    };
}

/// What:
///  The record at a path,
///  or nothing when it cannot be read or parsed.
/// Why:
///  Recovery reports such a record;
///  this pass only skips it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readRecord = (path) => parseMergeIntent(tryReadFile(path));
/// ```
fn read_record(record: &Path) -> Option<MergeIntent> {
    let bytes: Vec<u8> = read_plain_file(record, SMALL_FILE_LIMIT).ok()?;
    return parse_merge_intent(bytes.as_slice());
}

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
fn try_again<W: Write + ?Sized>(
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
fn try_again_reading<W: Write + ?Sized>(
    place: &WhereTheSavedMergesAre<'_>,
    session: &Session,
    record: &Path,
    intent: &MergeIntent,
    out: &mut W,
) -> Result<Attempt, GitStartFailure> {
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

/// What:
///  The captured work with every path whose bytes and mode equal the head commit's entry removed.
/// Why:
///  A merge saved behind a held commit captured the held commit's files as dirty;
///  after the held commit lands those bytes are the branch's,
///  and only what differs from the head is the person's edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const captureWithoutHeadBytes = (session, capture, head) => { const headEntries = lsTree(head); return filterLayers(capture, (path, layer) => layer !== headEntries[path]); };
/// ```
fn capture_without_head_bytes(
    session: &Session,
    capture: &crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture,
    old: &str,
    head: &str,
) -> Result<Option<crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture>, GitStartFailure>{
    let mut listings: Vec<Vec<u8>> = Vec::new();
    for commit in [old, head] {
        let output = session
            .run(&["ls-tree", "-r", "-z", "--full-tree", commit])
            .map_err(|why| {
                return GitStartFailure {
                    why,
                };
            })?;
        if !output.succeeded() {
            return Ok(Some(capture.clone()));
        }
        listings.push(output.stdout);
    }
    return Ok(capture_without_entries(
        capture,
        listings.first().map(Vec::as_slice).unwrap_or(&[]),
        listings.get(1).map(Vec::as_slice).unwrap_or(&[]),
    ));
}

/// What:
///  The captured work with every layer equal to an old or new head entry removed,
///  in one pass over each listing and one map lookup per listing entry.
/// Why:
///  A repository has many more entries than a capture has paths,
///  so looking through every entry for each captured path is quadratic work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const captureWithoutEntries = (capture, oldListing, headListing) => { const byPath = new Map(capture.paths.map((p, i) => [p.path, i])); for (const entry of records(oldListing).concat(records(headListing))) { const at = byPath.get(entry.path); if (at !== undefined) matchLayers(capture.paths[at], entry); } return capture; };
/// ```
pub(crate) fn capture_without_entries(
    capture: &crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture,
    old_listing: &[u8],
    head_listing: &[u8],
) -> Option<crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture>{
    let mut by_path: std::collections::HashMap<&[u8], usize> = std::collections::HashMap::new();
    for (at, path) in capture.paths.iter().enumerate() {
        by_path.insert(path.path.as_slice(), at);
    }
    let mut worktree_matches: Vec<bool> = vec![false; capture.paths.len()];
    let mut index_matches: Vec<bool> = vec![false; capture.paths.len()];
    for listing in [old_listing, head_listing] {
        for (path, before) in crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_git_runs::records(listing) {
            #[cfg(test)]
            {
                crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merges_made_again_on_a_moved_target::CAPTURE_LOOKUPS
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }
            let Some(at): Option<&usize> = by_path.get(path.as_slice()) else {
                continue;
            };
            let mut words = before.split(|byte| return *byte == b' ');
            let Some(mode): Option<&[u8]> = words.next() else {
                continue;
            };
            let Some(_kind): Option<&[u8]> = words.next() else {
                continue;
            };
            let Some(oid): Option<&[u8]> = words.next() else {
                continue;
            };
            let captured = &capture.paths[*at];
            if let Some(file) = &captured.worktree
                && file.mode.as_bytes() == mode
                && file.blob.as_bytes() == oid
            {
                worktree_matches[*at] = true;
            }
            if let Some(entry) = &captured.index
                && entry.mode.as_bytes() == mode
                && entry.oid.as_bytes() == oid
            {
                index_matches[*at] = true;
            }
        }
    }
    let mut paths = Vec::new();
    for (at, captured) in capture.paths.iter().enumerate() {
        let worktree = if worktree_matches[at] {
            None
        } else {
            captured.worktree.clone()
        };
        let index = if index_matches[at] {
            None
        } else {
            captured.index.clone()
        };
        if worktree.is_some() || index.is_some() {
            paths.push(crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::CapturedPath {
                path: captured.path.clone(),
                worktree,
                index,
            });
        }
    }
    if paths.is_empty() {
        return None;
    }
    return Some(crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture {
        commit: capture.commit.clone(),
        reference: capture.reference.clone(),
        paths,
    });
}

/// How many listing entries the capture filter looked up in the test build.
#[cfg(test)]
pub(crate) static CAPTURE_LOOKUPS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

/// What:
///  The same for a merge command,
///  followed by the recovery its round starts with.
/// Why:
///  A merge command recovers records too,
///  and the round has everything this needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recoverDeadMergesAfterMakingSavedOnesAgain(input, gitDir, root, commonDir): void; // throws the refusal
/// ```
pub(crate) fn recover_dead_merges_after_making_saved_ones_again(
    input: &IsolatedMergeInput<'_>,
    git_dir: &Path,
    root: &Path,
    common_dir: &Path,
) -> Result<(), Bail> {
    // What: a Git context with no leading options; `Some` states the shared Git directory.
    // Why:  this pass names its worktree to Git itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const git = { realGit, overlay, globalPrefix: [], commonDir };
    // ```
    let git: GitContext = GitContext {
        real_git: input.real_git.to_path_buf(),
        overlay: input.overlay.to_vec(),
        global_prefix: Vec::new(),
        common_dir: Some(common_dir.to_path_buf()),
        step_record: CurrentStepRecord::nothing(),
    };
    let repository: Vec<OsString> = of_identity(input.identity);
    let _made_again: bool = make_saved_merges_again(
        &WhereTheSavedMergesAre {
            git: &git,
            root,
            git_dir,
            common_dir,
            repository: repository.as_slice(),
            environment: input.environment,
            write_corrections: input.write_corrections,
            say_wait_each_command: true,
        },
        &mut std::io::stderr(),
    );
    // What: recovery of the records dead merges left, whose refusal is this function's own.
    // Why:  it runs right after the pass, which is the order every command takes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // recoverDeadMerges(input, gitDir, root);
    // ```
    return recover_dead_merges(input, git_dir, root);
}
