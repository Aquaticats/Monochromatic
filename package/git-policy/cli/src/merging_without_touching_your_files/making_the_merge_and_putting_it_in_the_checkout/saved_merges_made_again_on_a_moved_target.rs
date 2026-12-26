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
    parse_merge_intent,
};
/// The claim on one merge record,
/// so one finisher works on it at a time.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_record_claim::{
    RecordClaimTake,
    take_record_claim,
};
/// Whether recovery may write the index now.
/// Running Git in the worktree,
/// and its merge configuration.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::{
    Session,
};
/// Whether a merge another command left open stands in this checkout.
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
    WhereTheSavedMergesAre,
    Attempt,
};
/// The reading steps of one attempt to make a saved merge again.
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_reading::try_again_reading;
/// The capture filter used by tests through this module.
#[cfg(test)]
pub(crate) use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_capture::{
    CAPTURE_LOOKUPS,
    capture_without_entries,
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
    // What: the records as the pass acts on them.
    // Why:  each record is claimed on its own, so another finisher works on another record at the same time.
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
        // What: this finisher's claim on this record, or the process of another finisher that holds it.
        // Why:  two finishers on one record would make the merge twice and write a record the other removed.
        let _claim = match take_record_claim(record.as_path()) {
            Ok(RecordClaimTake::Took(held)) => held,
            Ok(RecordClaimTake::HeldBy(holder_pid)) => {
                debug(
                    "savedMergeMadeAgain",
                    format!("process {holder_pid} holds the claim on {}, so it is left to that finisher", record.display()).as_str(),
                );
                continue;
            }
            Err(error) => {
                debug(
                    "savedMergeMadeAgain",
                    format!(
                        "the claim on {} could not be taken: {}",
                        record.display(),
                        error.0
                    )
                    .as_str(),
                );
                continue;
            }
        };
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
