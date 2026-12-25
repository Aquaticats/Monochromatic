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
};
/// The mark of a merge that is installing in this worktree.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_install_guard::{
    dead_install_guard_owner,
    install_guard_holder,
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
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::OwnerLiveness;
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
    return_to_recovery,
    tell_that_it_was_not_made,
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
    let Ok(records) = list_merge_intents(place.git_dir) else {
        return false;
    };
    if records.is_empty() || another_merge_installs(place.git_dir) {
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
            Attempt::Not(why) => tell_that_it_was_not_made(place, &intent, why.as_str(), out),
            Attempt::Leave => {}
        }
    }
    return any;
}

/// What:
///  Whether a merge that still runs,
///  or a mark nothing can read,
///  is installing here.
/// Why:
///  Its records are its own until it ends;
///  recovery waits for it the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anotherMergeInstalls = (gitDir) => holder(gitDir) !== undefined && deadHolder(gitDir) === undefined;
/// ```
fn another_merge_installs(git_dir: &Path) -> bool {
    // What: `matches!` is whether the pair has one of the two shapes: no mark, or a mark whose owner ended.
    // Why:  every other answer, an unreadable mark included, means hands off.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return !(noMark || deadMark);
    // ```
    return !matches!(
        (
            install_guard_holder(git_dir),
            dead_install_guard_owner(git_dir)
        ),
        (Ok(None), _) | (Ok(Some(_)), Ok(Some(_)))
    );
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
    // What: a tuple of the three fields a saved merge has, matched at once.
    // Why:  a record without all three, or a parked one, is recovery's alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!sideRef || !typedRef || !targetRef || conflictPaths) return { kind: 'leave' };
    // ```
    let (Some(side_ref), Some(typed), Some(target)) = (
        intent.side_ref.as_deref(),
        intent.typed_ref.as_deref(),
        intent.target_ref.as_deref(),
    ) else {
        return Attempt::Leave;
    };
    if intent.conflict_paths.is_some()
        || intent.repository_root.as_path() != place.root
        || !matches!(owner_liveness(intent, record), Ok(OwnerLiveness::Dead))
        || answer(session, &["symbolic-ref", "--quiet", "HEAD"]).as_deref() != Some(target)
    {
        return Attempt::Leave;
    }
    let Some(head) = answer(
        session,
        &["rev-parse", "--verify", "--quiet", "HEAD^{commit}"],
    ) else {
        return Attempt::Leave;
    };
    if head == intent.old_oid || is_behind(session, intent.new_oid.as_str(), head.as_str()) {
        return Attempt::Leave;
    }
    // What: a record holding the person's captured edits is never made again, and its owner is told so.
    // Why:  those bytes were taken against the target as it was; recovery puts them back and ends the record at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (carried) return isContained(typedRef, head) ? leave : not(...);
    // ```
    if intent.carried.is_some() {
        if is_behind(session, typed, head.as_str()) {
            return Attempt::Leave;
        }
        return Attempt::Not(String::from(
            "it was saved over uncommitted changes to files it writes, which only a merge run by hand carries",
        ));
    }
    if a_merge_is_open_in(place.git_dir) || !may_write(place.git_dir, false, out) {
        return Attempt::Leave;
    }
    let typed_commit: String = format!("{typed}^{{commit}}");
    let Some(tip) = answer(
        session,
        &["rev-parse", "--verify", "--quiet", typed_commit.as_str()],
    ) else {
        return Attempt::Not(format!("{} no longer exists", short(typed)));
    };
    // What: a target that already holds the branch gets no second merge.
    // Why:  the person made it by hand, and recovery ends the record as it does today.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isBehind(tip, head)) return { kind: 'leave' };
    // ```
    if is_behind(session, tip.as_str(), head.as_str()) {
        return_to_recovery(place, intent);
        return Attempt::Leave;
    }
    if !is_behind(session, intent.old_oid.as_str(), head.as_str()) {
        return Attempt::Not(format!(
            "{} no longer holds the commit it was saved on",
            short(target)
        ));
    }
    if is_behind(session, head.as_str(), tip.as_str()) {
        return Attempt::Not(format!(
            "{} now holds all of {}, so merging is a fast-forward and no longer the merge commit that was saved",
            short(typed),
            short(target)
        ));
    }
    return match commit_the_merge(place, session, intent, (head.as_str(), tip.as_str(), typed)) {
        Ok((merged, report)) => {
            rewrite_the_record(session, place, intent, side_ref, (head, merged, report))
        }
        Err(why) => Attempt::Not(why),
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
