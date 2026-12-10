//! What:
//!  The word-level second pass after a forwarded merge,
//! rebase,
//! cherry-pick or revert that Git stopped with a conflict:
//!  each conflict that command created is re-merged from the index stages,
//! and a file whose every part resolves is
//!  written to the worktree,
//! staged as resolved,
//! and listed on standard error and in the journal.
//! Why:
//!  The owner decided on 2026-11-03 (`doc/planning/cli-git-merge-auto-resolution.md`) that a person's merge gets this pass.
//!  The pass touches only the paths that were not conflicted before the command ran,
//! so a file the person is resolving by
//!  hand (it is still unmerged when a later command fails on it) is never replaced,
//! and it reads the stage blobs,
//! never the
//!  marked-up worktree file,
//! so `merge.conflictStyle` does not matter.
//! Git's exit status is kept:
//! the operation is not finished,
//!  the person finishes it (`git commit`,
//! `git rebase --continue`,
//! ...),
//! and a script that tests the status still stops.
//!  A file that does not resolve,
//! and a file whose staging fails,
//! stays exactly as Git left it.
//!
//! The paths the pass watches,
//! and the conflicts the index holds for them,
//! live in `merge_second_pass_worktree_watch.rs`;
//! the awaited re-merge of those conflicts lives in `merge_second_pass_worktree_remerge.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const watch = watchBefore(forward); const code = await runGit(forward); if (code !== 0) await resolveAfter(watch, forward, stderr);
//! ```

use crate::reading_what_git_saved_on_disk::reading_branches_tags_and_markers::operation_in_progress::conflicted_paths;
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::CoordinatedForward;
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::{
    debug,
    warn,
};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_conflicts::Conflict;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_finish::plan_finish;
/// The finish a resolved operation is ended by,
/// and the words of one that failed.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_finish_step::finishing;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_finish_words::split_cmdline;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_git_runner::{
    ContextRunner,
    GitRunner,
    config_options,
};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_message::{
    a_merge_is_waiting,
    keep_the_pass_lines,
    part_lines_block,
    prepare_the_message,
};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_report::REPORT_MARK;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_tree::announce;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_verdicts::{
    AttributeSource,
    Merged,
    is_attributes_path,
};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_resolution::Resolution;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_resolution::UnfinishedOperation;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_resolution::WhatAFailedFinishLeft;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_unchanged::{
    Held,
    held_paths,
};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_words::{
    closing_words,
    moved_words,
    unreadable_words,
};
/// The words a control of the unfinished report reads,
/// which the resolution file writes.
#[cfg(test)]
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_words::{
    ending_command,
    unfinished_words,
};
use crate::safe_file_saving::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_message_text;
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::writing_to_the_system_journal::CLIENT_IDENTIFIER;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::io::Write;

use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_remerge::{
    SecondPassParts,
    second_pass_parts,
};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_watch::Watch;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_watch::conflicts_of_index;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_watch::{
    index_entries,
    layout_of,
    why_no_second_pass,
};

/// Import the tag this module's diagnostics carry.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_remerge::TAG;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_words::LINE_PREFIX;

/// What:
///  After a forwarded operation that exited with a non-zero status,
/// re-merge the conflicts it created.
/// Why:
///   See the module comment.
/// Every outcome that is not a resolution goes to the diagnostic log with its reason,
/// and the
///  operation's own output and status stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function resolveAfter(watch: Watch | undefined, forward: CoordinatedForward, code: number, stderr: Writable): Promise<void>;
/// ```
pub(crate) fn resolve_after(
    watched: Option<&Watch>,
    forward: &CoordinatedForward,
    code: i32,
    stderr: &mut dyn Write,
    finishes: &mut crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_finish_nesting::FinishingDepth,
) -> Resolution {
    if code == 0 {
        return Resolution::Nothing;
    }
    let Some(watch) = watched else {
        // What: the pass is off, and a command that stopped with an index of its own is told so when it holds conflicts.
        // Why:  the words name the variable to unset, and a person who sees only Git's markers has none to look for.
        if let Some(words) = why_no_second_pass(forward)
            && let Err(error) = stderr.write_all(words.as_bytes())
        {
            debug(
                TAG,
                format!("standard error did not take the words about the pass: {error}").as_str(),
            );
        }
        return Resolution::Nothing;
    };
    let Some(layout) = layout_of(forward) else {
        debug(
            TAG,
            "the layout cannot be read in process after the command; no second pass",
        );
        return Resolution::Nothing;
    };
    let Some(entries) = index_entries(&layout) else {
        debug(
            TAG,
            "the index cannot be read in process after the command; no second pass",
        );
        return Resolution::Nothing;
    };
    let created: BTreeSet<Vec<u8>> = conflicted_paths(entries.as_slice())
        .difference(&watch.unmerged_before)
        .cloned()
        .collect();
    if created.is_empty() {
        return Resolution::Nothing;
    }
    let conflicts: Vec<Conflict> = conflicts_of_index(entries.as_slice(), &created);
    // What the worktree held at the moment the command left these conflicts, read before the merge looks at any stage: an edit made while the merge runs must not become the baseline it is compared with.
    let held: BTreeMap<Vec<u8>, Held> = held_paths(layout.worktree_root.as_path(), &created);
    let context: GitContext = GitContext {
        real_git: forward.real_git.clone(),
        overlay: forward.overlay.clone(),
        global_prefix: config_options(
            &forward.command.arguments[..forward.command.subcommand_index],
        ),
        common_dir: Some(layout.common_dir.clone()),
        step_record: CurrentStepRecord::nothing(),
    };
    // From the top of the worktree, so the paths of the stages mean what they say.
    //  The repository is the one the invocation located, named by its own Git directory and worktree top: a Git directory
    //  beside the work tree is found only when it is named, and the pair Git answered is the per-worktree directory a
    //  linked worktree needs rather than the common one.
    let repository: Vec<std::ffi::OsString> =
        crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::repository_selection::of_identity(&forward.identity);
    let runner: ContextRunner<'_> = ContextRunner {
        context: &context,
        cwd: layout.worktree_root.as_path(),
        without_prefix: false,
        repository,
        object_directory: None,
        environment: Vec::new(),
    };
    // A rule file the merge left conflicted is Git's marker file in the worktree, so no rule of it can be read: the pass re-merges nothing rather than trust a line between the markers.
    let mut attributes_conflict: bool = false;
    for path in conflicted_paths(entries.as_slice()) {
        if is_attributes_path(path.as_slice()) {
            attributes_conflict = true;
        }
    }
    let source: AttributeSource<'_> = if attributes_conflict {
        AttributeSource::Unknown
    } else {
        AttributeSource::Invocation
    };
    // The pass and the write of its files await every Git start they make, so the person's command reaches them through one entry of the runtime.
    let parts: SecondPassParts = match monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
        second_pass_parts(
            &runner,
            conflicts.as_slice(),
            source,
            &layout,
            &held,
            stderr,
        ),
    ) {
        Ok(Some(found)) => found,
        Ok(None) => return Resolution::Nothing,
        Err(refusal) => {
            warn(TAG, format!("the second merge pass could not be run, so the conflicts stay as Git left them: {refusal}").as_str());
            return Resolution::Nothing;
        }
    };
    let installed: Vec<Merged> = parts.files;
    let moved_names: Vec<String> = parts.moved;
    let unreadable_names: Vec<String> = parts.unreadable;
    let operation: String = String::from_utf8_lossy(forward.command.word()).into_owned();
    let mut text: String = String::new();
    for line in announce(
        LINE_PREFIX,
        (CLIENT_IDENTIFIER, operation.as_str()),
        installed.as_slice(),
    ) {
        text.push_str(line.as_str());
        text.push('\n');
    }
    let remaining: usize = conflicted_paths(entries.as_slice())
        .len()
        .saturating_sub(installed.len());
    // Every conflicted file resolved: end the operation the way a clean run does, if the options say how.
    let planned = if remaining == 0 {
        match monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(branch_merge_options(
            &runner,
            layout.git_dir.as_path(),
            &forward.command,
        )) {
            Ok(Some(configured)) => plan_finish(
                &forward.command,
                forward.environment.as_slice(),
                layout.git_dir.as_path(),
                configured.as_slice(),
                finishes,
            ),
            // A setting that cannot be read is no set of options, and the finish is then not made.
            Ok(None) | Err(_) => None,
        }
    } else {
        None
    };
    let mut names: Vec<String> = Vec::new();
    for file in &installed {
        names.push(path_message_text(file.path.as_slice()));
    }
    let listed: String = names.join(", ");
    // What the pass staged is said whether or not a finish follows: a finish that fails must not be the only account of it.
    text.push_str(
        format!(
            "{LINE_PREFIX}{REPORT_MARK}: staged as resolved by the second merge pass: {listed}. "
        )
        .as_str(),
    );
    if !moved_names.is_empty() {
        // A path the pass left is said in the same breath, so the person knows why it still conflicts.
        text.push_str(moved_words(moved_names.as_slice()).as_str());
    }
    if !unreadable_names.is_empty() {
        // A path nobody could compare is its own reason, never the one about an edit.
        text.push_str(unreadable_words(unreadable_names.as_slice()).as_str());
    }
    if planned.is_none() {
        text.push_str(format!("{}\n", closing_words(operation.as_str(), remaining)).as_str());
    } else {
        text.push_str(
            format!(
                "The wrapper finishes the {operation} below, the way Git finishes a clean run.\n"
            )
            .as_str(),
        );
    }
    if let Err(error) = stderr.write_all(text.as_bytes()) {
        debug(
            TAG,
            format!("standard error did not take the list of merged files: {error}").as_str(),
        );
    }
    let Some(plan) = planned else {
        // What: a merge the pass settled parts of and no finish concludes gains the lines in the message that the commit
        //       concluding it reads.
        // Why:  The person may still have files to resolve, or an option the wrapper does not read leaves Git's own
        //       completion in their hands; whichever command commits the merge, it reads `MERGE_MSG`, and that is where
        //       the lines go. A cherry-pick, a revert or a rebase writes its own commit's message into that same file,
        //       and the state Git leaves for it is not always there to say so (a pick told `--no-commit` leaves none),
        //       so the command's own word is what keeps a pick's message as it is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (aMergeIsWaiting(layout.gitDir, command.word())) keepThePassLines(layout.gitDir, installed);
        // ```
        if a_merge_is_waiting(layout.git_dir.as_path(), forward.command.word())
            && let Err(reason) = keep_the_pass_lines(layout.git_dir.as_path(), installed.as_slice())
        {
            warn(TAG, reason.as_str());
        }
        return Resolution::Nothing;
    };
    // What: the message the commit that ends this operation reads, written before the top level runs that commit.
    // Why:  The conflict hint names files the pass has just resolved, so it goes; and a merge's message then carries one
    //       line per part the pass settled, which is what the owner asked a reader of the history to see.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // prepareTheMessage(plan.gitDir, plan.operation, partLinesBlock(installed));
    // ```
    prepare_the_message(
        plan.git_dir.as_path(),
        plan.operation,
        part_lines_block(installed.as_slice()).as_deref(),
    );
    // What: the finish runs as a step of the top level, so the pass answers with what the words of a failed finish read.
    // Why:  The commit and the continuation are commands only the top level runs; the index of a failed finish is read after it answers, never now.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const word = command.word(); return { finishing: finishing(plan, prefix, word, environment), listed, operation, layout };
    // ```
    return Resolution::Handed(Box::new(UnfinishedOperation {
        finishing: Box::new(finishing(
            plan,
            forward.command.arguments[..forward.command.subcommand_index].to_vec(),
            forward.command.word().to_vec(),
            forward.environment.clone(),
        )),
        left: WhatAFailedFinishLeft {
            listed,
            operation,
            layout,
        },
    }));
}

/// What:
///  The words of `branch.<name>.mergeoptions` for the branch that is checked out,
/// which Git parses before the command line of a
///  merge (`builtin/merge.c` lines 1387 to 1409),
/// or nothing when the value cannot be read as Git reads it.
/// Why:
///   A merge or a pull applies the setting to the merge it runs,
/// so the finish reads the same words and applies them to the
///  options it reads;
/// `--no-commit` there stops the finished merge as a clean one stops.
///   A detached `HEAD` has no branch and so no setting (`merge.c` lines 1388 to 1394).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function branchMergeOptions(runner, gitDir, command): Promise<string[] | undefined>;
/// ```
async fn branch_merge_options(
    runner: &ContextRunner<'_>,
    git_dir: &std::path::Path,
    command: &crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::forwarded_command::ResolvedCommand,
) -> Option<Vec<std::ffi::OsString>> {
    if !matches!(command.word(), b"merge" | b"pull") {
        return Some(Vec::new());
    }
    let head: String = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at(
        git_dir.join("HEAD").as_path(),
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::SMALL_FILE_LIMIT,
    )
    .ok()?;
    let Some(branch) = head.trim().strip_prefix("ref: refs/heads/") else {
        return Some(Vec::new());
    };
    let key: String = format!("branch.{branch}.mergeoptions");
    return match runner
        .run(&["config", "--get", key.as_str()], None, None)
        .await
    {
        Ok(reply) if reply.code == Some(1) => Some(Vec::new()),
        Ok(reply) if reply.code == Some(0) => {
            split_cmdline(String::from_utf8_lossy(&reply.stdout).trim_end_matches('\n'))
        }
        Ok(_) => None,
        Err(reason) => {
            debug(
                TAG,
                format!("{key} could not be read ({reason}), so the finish is not made").as_str(),
            );
            None
        }
    };
}

/// Controls for the index reading and the restore records.
#[cfg(test)]
#[path = "merge_second_pass_worktree_tests.rs"]
mod tests;

/// Controls for the layouts a person's merge names its repository with,
/// and the one that leaves the pass off.
#[cfg(test)]
#[path = "merge_second_pass_worktree_a_named_repository_tests.rs"]
mod a_named_repository_tests;
