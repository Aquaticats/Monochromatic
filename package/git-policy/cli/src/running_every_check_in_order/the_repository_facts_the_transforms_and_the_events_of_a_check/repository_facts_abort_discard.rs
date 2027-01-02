//! What:
//!  What one abort form would discard besides the operation's own state,
//!  read from real Git's own listings.
//! Why:
//!  An operation that stopped with conflicts has made the worktree unclean by itself,
//!  and its abort exists to let that state go;
//!  what must not go is the person's own work,
//!  the conflict resolutions and edits made while the operation waited.
//!  Those are exactly the paths where the worktree or the index differs from
//!  the merge result Git recorded (`AUTO_MERGE`),
//!  and for the operations that record no result the whole uncommitted state,
//!  because a rebase,
//!  a pick and an `am` return with a hard reset that keeps nothing.
//!  Every answer is Git's own;
//!  nothing here guesses a path.
//!  The two listings are kept apart rather than merged,
//!  because a refusal has to say which of the two holds the work it would discard:
//!  a staged resolution and an edit in the worktree are two different things,
//!  and one erased index entry is a third.
//!  The argument lists of the questions this file asks and the readings of their answers are
//!  `repository_facts_abort_discard_query_arguments_and_readings.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const discard = await abortDiscard(facts, GuardedCommand.AbortMerge);
//! // discard.kind === 'waiting' && discard.paths // ['a.rs', 'notes.md']
//! ```

use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_abort_operation::{
    AbortOperation,
    OperationEnd,
    OperationState,
    RestoredRevision,
    SKIP_RESTORES,
    abort_is_live,
    ended_operation,
    in_progress_operation,
    restored_revision,
};
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::repository_facts_abort_discard_query_arguments_and_readings::StateAnswer;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::repository_facts_abort_discard_query_arguments_and_readings::both_listings;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::repository_facts_abort_discard_query_arguments_and_readings::listed_paths;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::repository_facts_abort_discard_query_arguments_and_readings::merge_changed_paths_query;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::repository_facts_abort_discard_query_arguments_and_readings::merge_result_queries;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::repository_facts_abort_discard_query_arguments_and_readings::state_answer;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::repository_facts_abort_discard_query_arguments_and_readings::state_query_arguments;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::repository_facts_abort_discard_query_arguments_and_readings::uncommitted_queries;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::repository_facts_abort_discard_query_arguments_and_readings::unresolved_query;
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::GitFacts;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::AbortDiscard;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::DiscardBaseline;
/// `use` brings the names this file needs from the sibling modules that own them.
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::the_output_a_captured_query_gives::MetadataOutput;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::repository_facts_abort_discard_query_arguments_and_readings::index_against_query;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::repository_facts_abort_discard_query_arguments_and_readings::paths_of_the_merge_query;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::ApartFromTheMerge;
use std::collections::HashSet;
use std::ffi::{
    OsStr,
    OsString,
};
use std::path::PathBuf;

/// What:
///  The paths the operation is still stopped at,
///  or why Git could not name them.
/// Why:
///   The reading that compares each side with the other cannot tell an untouched conflicted path from an edit,
/// and no more can be proved about it without a recorded result;
///  a listing that failed is a failure and never an empty answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function unresolvedPaths(facts: GitFacts): Promise<Buffer[]>; // throws
/// ```
fn unresolved_paths(facts: &mut GitFacts) -> Result<Vec<Vec<u8>>, String> {
    let answer: MetadataOutput = facts.query(
        unresolved_query(facts.global_prefix.as_slice()),
        "the paths the operation still stands at",
    )?;
    return listed_paths(&answer);
}

/// What:
///  The result Git computed for the conflict it stopped at (`AUTO_MERGE`),
///  or nothing when no result is recorded.
///  `Result<Option<String>, B>` is "either success naming the result or failure `B`".
/// Why:
///   Every operation that stops at a conflict with the merge machinery records that result,
///  not only a merge:
///  a rebase,
/// a pick and an `am` leave `AUTO_MERGE` behind too (measured with Git 2.56.0),
///  and a path that still holds it was never touched by the person.
///  A repository without the ref (an older Git) has no recorded result to compare with,
///  so the readings fall back to comparing each side with the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergeResultOid(facts: GitFacts): Promise<string | undefined>;
/// ```
fn merge_result_oid(facts: &mut GitFacts) -> Result<Option<String>, String> {
    let mut arguments: Vec<OsString> = facts.global_prefix.to_vec();
    for token in ["rev-parse", "--verify", "--quiet", "AUTO_MERGE"] {
        arguments.push(OsString::from(token));
    }
    let output: MetadataOutput = facts.query(arguments, "the merge result")?;
    return match output.success {
        true => Ok(Some(
            String::from_utf8_lossy(&output.stdout).trim().to_owned(),
        )),
        false => Ok(None),
    };
}

/// What:
///  The worktree and index paths that differ from the result Git recorded for the conflict it stopped at,
///  with a recorded `rerere` postimage and the word-level second pass's own resolution counted as Git's own work,
///  or nothing when no result is recorded.
/// Why:
///   The abort carve-out and the conflict-side guard both judge what a person wrote over Git's own result,
///  so both read the same two listings and the same comparisons,
///  and a path that still holds what Git wrote there is never called the person's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workBesideTheRecordedResult(facts: GitFacts): Promise<[Buffer[], Buffer[]] | undefined>;
/// ```
pub(crate) fn work_beside_the_recorded_result(
    facts: &mut GitFacts
) -> Result<Option<(Vec<Vec<u8>>, Vec<Vec<u8>>)>, String> {
    let Some(auto_merge) = merge_result_oid(facts)? else {
        return Ok(None);
    };
    let queries = merge_result_queries(facts.global_prefix.as_slice());
    let first: MetadataOutput =
        facts.query(queries[0].clone(), "the paths this command would discard")?;
    let second: MetadataOutput = facts.query(
        queries[1].clone(),
        "the staged paths this command would discard",
    )?;
    let mut worktree_paths: Vec<Vec<u8>> = listed_paths(&first)?;
    let index_paths: Vec<Vec<u8>> = listed_paths(&second)?;
    // A path whose file is exactly the postimage a recorded rerere resolution put there is Git's own work,
    //  not the person's: anything else, or anything that cannot be compared, stays counted as theirs.
    if !worktree_paths.is_empty() {
        let excused: Vec<Vec<u8>> =
            crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_abort_discard_rerere::paths_a_recorded_rerere_resolution_put_there(
                facts,
                worktree_paths.as_slice(),
            );
        worktree_paths = worktree_paths
            .into_iter()
            .filter(|path| return !excused.contains(path))
            .collect();
    }
    let excused: Vec<Vec<u8>> =
        crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_abort_discard_second_pass::paths_the_second_pass_resolved(
            facts,
            auto_merge.as_str(),
            worktree_paths.as_slice(),
            index_paths.as_slice(),
        );
    let worktree_kept: Vec<Vec<u8>> = worktree_paths
        .into_iter()
        .filter(|path| return !excused.contains(path))
        .collect();
    let index_kept: Vec<Vec<u8>> = index_paths
        .into_iter()
        .filter(|path| return !excused.contains(path))
        .collect();
    return Ok(Some((worktree_kept, index_kept)));
}

/// What:
///  The commit Git recorded for the tree an abort writes back,
///  read from the file its own implementation reads.
/// Why:
///   A rebase records its original head in `rebase-merge/orig-head`
///  or `rebase-apply/orig-head`,
///  and a pick sequence in `sequencer/head`;
///  a record that cannot be read,
///  that is not a regular file,
///  or that does not hold a commit id,
///  is a failure and never a quiet fall back to `HEAD`,
///  because the refusal it earns must not read as clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function recordedCommit(answer: StateAnswer, record: 'sequencer/head'): Promise<string>; // throws
/// ```
fn recorded_commit(
    answer: &StateAnswer,
    record: &OsStr,
) -> Result<OsString, String> {
    let mut place: Option<&PathBuf> = None;
    for (name, path) in &answer.restored_paths {
        if OsStr::new(name) == record {
            place = Some(path);
            break;
        }
    }
    let Some(path) = place else {
        return Err(format!(
            "could not read the commit this abort restores: the wrapper asked Git for no record named {}.",
            record.to_string_lossy()
        ));
    };
    let text: String =
        crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_abort_discard_record::read_the_record(path)?;
    let commit: &str = text.trim();
    if commit.is_empty() || !commit.bytes().all(is_hex_digit) {
        return Err(format!(
            "could not read the commit this abort restores: Git records it in {} and the file holds no commit id.",
            path.display()
        ));
    }
    return Ok(OsString::from(commit));
}

/// Whether one byte of a record is a hexadecimal digit,
///  which every commit id's bytes are.
fn is_hex_digit(byte: u8) -> bool {
    return byte.is_ascii_hexdigit();
}

/// What:
///  Which paths the abort of `command` would discard besides the operation's own state,
///  and the revision whose tree it writes back.
///  `Result<A, B>` is "either success `A` or failure `B`".
/// Why:
///   This is the one question the guard asks before it saves anything:
///  the command's own operation absent means Git refuses it,
///  a waiting operation means these paths are the person's own work,
///  and the revision is the tree the abort writes back over the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function abortDiscard(facts: GitFacts, command: GuardedCommand): Promise<AbortDiscard>;
/// ```
pub(crate) fn abort_discard(
    facts: &mut GitFacts,
    command: GuardedCommand,
) -> Result<AbortDiscard, String> {
    let Some((aborted, ends)): Option<(AbortOperation, OperationEnd)> = ended_operation(command)
    else {
        return Ok(AbortDiscard::NothingWaiting);
    };
    let state_output: MetadataOutput = facts.query(
        state_query_arguments(facts.global_prefix.as_slice()),
        "the operation state",
    )?;
    if !state_output.success {
        let detail: String = String::from_utf8_lossy(&state_output.stderr)
            .lines()
            .next()
            .unwrap_or_default()
            .trim()
            .to_string();
        return Err(format!("could not read the operation state: {detail}"));
    }
    let answer: StateAnswer = state_answer(state_output.stdout.as_slice())?;
    let state: OperationState = answer.state;
    if !abort_is_live(aborted, state) {
        // This command's own state is absent: Git refuses it, and it discards nothing.
        return Ok(AbortDiscard::NothingWaiting);
    }
    // A skip writes back the tree it stopped at, which is `HEAD`; an abort writes back the record its own
    //  implementation reads (`restored_revision`).
    let restored: OsString = match ends {
        OperationEnd::Skip => OsString::from(SKIP_RESTORES),
        OperationEnd::Abort => match restored_revision(aborted, state) {
            RestoredRevision::Named(name) => name.to_os_string(),
            RestoredRevision::StateFile(record) => recorded_commit(&answer, record)?,
        },
    };
    // Git records the result it computed for the conflict it stopped at, whichever operation stopped there,
    //  so the person's own work is what differs from that result;
    //  where no result is recorded there is no baseline that tells Git's own conflict text from a resolution,
    //  and every uncommitted change is at risk.
    let recorded_work = work_beside_the_recorded_result(facts)?;
    let recorded: bool = recorded_work.is_some();
    let (mut worktree_paths, mut index_paths, baseline): (
        Vec<Vec<u8>>,
        Vec<Vec<u8>>,
        DiscardBaseline,
    ) = match recorded_work {
        Some((worktree, index)) => (worktree, index, DiscardBaseline::RecordedResult),
        None => {
            let queries = uncommitted_queries(facts.global_prefix.as_slice());
            let first: MetadataOutput =
                facts.query(queries[0].clone(), "the paths this command would discard")?;
            let second: MetadataOutput = facts.query(
                queries[1].clone(),
                "the staged paths this command would discard",
            )?;
            (
                listed_paths(&first)?,
                listed_paths(&second)?,
                DiscardBaseline::OperationStart,
            )
        }
    };
    // A merge abort asks the ignored- and untracked-file questions only about the paths it can write back.
    let mut written_paths: Option<Vec<Vec<u8>>> = None;
    // A path the merge did not change, whose index entry is the restored commit's, is one the abort leaves alone:
    //  `git reset --merge` updates only paths whose entry differs, as one committed while the merge waited no longer does.
    let mut paths_of_the_merge: Option<HashSet<Vec<u8>>> = None;
    if aborted == AbortOperation::Merge
        && ends == OperationEnd::Abort
        && baseline == DiscardBaseline::RecordedResult
    {
        let of_the_merge: MetadataOutput = facts.query(
            paths_of_the_merge_query(facts.global_prefix.as_slice()),
            "the paths the merge changed from its start",
        )?;
        if of_the_merge.success {
            let merged: HashSet<Vec<u8>> = listed_paths(&of_the_merge)?.into_iter().collect();
            let against: MetadataOutput = facts.query(
                index_against_query(facts.global_prefix.as_slice(), restored.as_os_str()),
                "the staged paths that differ from the restored commit",
            )?;
            let differing: HashSet<Vec<u8>> = listed_paths(&against)?.into_iter().collect();
            let mut kept_worktree: Vec<Vec<u8>> = Vec::new();
            for path in worktree_paths {
                if merged.contains(&path) || differing.contains(&path) {
                    kept_worktree.push(path);
                }
            }
            worktree_paths = kept_worktree;
            let mut kept_index: Vec<Vec<u8>> = Vec::new();
            for path in index_paths {
                if merged.contains(&path) || differing.contains(&path) {
                    kept_index.push(path);
                }
            }
            index_paths = kept_index;
            paths_of_the_merge = Some(merged);
        }
    }
    // What: for `git merge --abort`, a worktree path is judged only when the merge itself changed the path,
    //       or when the index holds content for it, which Git's reset discards.
    // Why:  Git's merge reset writes back only paths whose tree differs between `HEAD` and the merge's recorded result,
    //       so an unstaged edit on any other path survives the abort and is no work to refuse it for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (aborted === 'merge' && baseline === 'recorded-result') {
    //   const changed = listedPaths(await facts.query(mergeChangedPathsQuery(prefix), 'the paths the merge changed'));
    //   worktreePaths = worktreePaths.filter((path) => changed.includes(path) || indexPaths.includes(path));
    // }
    // ```
    if aborted == AbortOperation::Merge && baseline == DiscardBaseline::RecordedResult {
        let changed_answer: MetadataOutput = facts.query(
            merge_changed_paths_query(facts.global_prefix.as_slice()),
            "the paths the merge changed",
        )?;
        let changed: Vec<Vec<u8>> = listed_paths(&changed_answer)?;
        // The worktree and index differences and the merge's own changed paths are what the reset can touch.
        written_paths = Some(both_listings(
            both_listings(worktree_paths.clone(), index_paths.clone()),
            changed.clone(),
        ));
        let mut kept: Vec<Vec<u8>> = Vec::<Vec<u8>>::with_capacity(worktree_paths.len());
        for path in worktree_paths {
            let mut still_named: bool = false;
            for one in &changed {
                if one == &path {
                    still_named = true;
                    break;
                }
            }
            if !still_named {
                for one in &index_paths {
                    if one == &path {
                        still_named = true;
                        break;
                    }
                }
            }
            if still_named {
                kept.push(path);
            }
        }
        worktree_paths = kept;
    }
    // Without a recorded result, a path the operation is still stopped at holds either the conflict text Git wrote
    //  there or a resolution the person wrote over it, and nothing the wrapper can read tells the two apart:
    //  a checked-in strategy's text names its own temporary files (the `resolve` strategy does: measured, its markers
    //  read `.merge_file_1xHykn` and the name is fresh each time), a custom merge driver writes whatever it likes,
    //  and an older Git records no result at all. So those paths are kept too, and named as ones the wrapper cannot
    //  judge, which refuses the command rather than risk a resolution that exists nowhere else.
    let conflicted: Vec<Vec<u8>> = match recorded {
        true => Vec::<Vec<u8>>::new(),
        false => unresolved_paths(facts)?,
    };
    if aborted == AbortOperation::Merge && written_paths.is_none() {
        // With no recorded result, the conflict's own uncommitted paths are the ones the reset can touch as well.
        written_paths = Some(both_listings(
            both_listings(worktree_paths.clone(), index_paths.clone()),
            conflicted.clone(),
        ));
    }
    // A path the worktree no longer holds is no work of the person's: the reset writes the tree back over it.
    //  The answer is read from the filesystem, after the location Git already named.
    let top: Option<PathBuf> =
        crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_abort_discard_worktree_entries::worktree_top(facts);
    let mut held: Vec<Vec<u8>> = Vec::<Vec<u8>>::with_capacity(worktree_paths.len());
    for path in worktree_paths {
        if crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_abort_discard_worktree_entries::holds_an_entry(
            top.as_deref(),
            path.as_slice(),
        ) {
            held.push(path);
        }
    }
    worktree_paths = held;
    // The content a whole index entry holds is work the command would discard;
    //  a path whose index entry was erased holds none, and the reset writes the tree back over it,
    //  so it is no reason to refuse the command.
    let staged: Vec<Vec<u8>> = crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_facts_staged_entries::staged_entries(
        facts,
        index_paths.as_slice(),
    )?;
    let mut apart_from_the_merge: ApartFromTheMerge = ApartFromTheMerge::default();
    if let Some(merged) = &paths_of_the_merge
        && !staged.is_empty()
    {
        // The paths whose file differs from what is staged.
        let edited_answer: MetadataOutput = facts.query(
            uncommitted_queries(facts.global_prefix.as_slice())[0].clone(),
            "the files that differ from what is staged",
        )?;
        let edited: HashSet<Vec<u8>> = listed_paths(&edited_answer)?.into_iter().collect();
        for path in &staged {
            if merged.contains(path) {
                continue;
            }
            if edited.contains(path) {
                apart_from_the_merge.edited_since.push(path.clone());
            } else {
                apart_from_the_merge.as_staged.push(path.clone());
            }
        }
    }
    return Ok(AbortDiscard::Waiting {
        in_progress: in_progress_operation(aborted, state),
        ends,
        restored,
        baseline,
        worktree: both_listings(worktree_paths, Vec::new()),
        staged,
        conflicted,
        apart_from_the_merge,
        written_paths,
    });
}

/// The queries,
/// their readings and the paths they name.
#[cfg(test)]
#[path = "repository_facts_abort_discard_tests.rs"]
mod tests;
