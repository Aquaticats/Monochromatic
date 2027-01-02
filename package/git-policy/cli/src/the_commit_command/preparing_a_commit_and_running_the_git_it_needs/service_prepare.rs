//! What:
//!  The preparation of a commit that goes through the resident service:
//! the private index,
//! the selection UI,
//! the policies,
//!  the settled changes,
//! and the facts the landing needs,
//! for every command line.
//! Why:
//!  The service lands what is prepared here,
//! so the preparation covers every shape of commit:
//! a branch,
//! a detached head or a branch that does not exist yet,
//! an ordinary commit or the conclusion of a merge,
//! a cherry-pick or a revert,
//! a selection by path,
//! by `--include`,
//! by `--patch`/`--interactive` or by a pathspec file,
//! and a policy that rewrote a file.
//! Whatever Git alone can answer (an unmerged index,
//! nothing to commit) is marked for Git to answer in the scratch repository,
//! so its words and its exit status are the person's.
//! Nothing here locks anything,
//! and nothing is registered
//!  (`doc/planning/cli-git-resident-service.md`,
//! "Landing every command line").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const prepared = await prepare(invocation, checks, request, scratchName, attempt);
//! ```

/// Whether a conflicting merge beside staged files is still unfinished in a worktree.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_left_by_a_dead_process::a_stopped_merge_waits;
/// How a commit chooses what it takes.
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::TransactionMode;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_conclusion::events_with_changed_summary;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::copied_function_notes::{
    COPIED_FUNCTION_WARNING_CODE,
    copied_function_notes,
};
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_selection::{IndexSelection, prepare_interactive_selection};
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_index_listings::{list_changed_index_paths, write_private_tree};
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_index_listings::the_private_index_or_refuse;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_named_worktree_entries::StagedNamedFiles;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_prepare_part_durations::PreparePartClock;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::{
    CommitInvocation,
    TransactionResult,
    TransactionStop,
};
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_worktree_records::selected_worktree_records_after_a_retry;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::named_paths_of_selection::named_paths_of_selection;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::service_prepare_changes_config_and_pathspec_steps::{
    changes_of,
    normalized,
};
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::service_prepare_own_git_steps::{
    base_tree_of,
};
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_prepare_ready_shapes::ReadyShape;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_prepare_ready_shapes::Prepared;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_prepare_ready_shapes::Ready;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::service_prepare_selection_refusals::staged_deletion_ending;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::service_prepare_the_commit_index::{
    IndexBuilt,
    the_commit_index,
};
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::service_prepare_the_policies::the_policies;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::service_prepare_the_ready_shape::the_ready_shape;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::service_prepare_what_it_reads::{
    Preparation,
    read_the_setup,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_pruned::reach_service_phase;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_replay_the_captured_change::Retry;
/// The stamp a capture of this command's own state is made under.
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::capture_stamp;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::service_replay::already_committed_result;
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::ShippedChecks;
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    StageRequest,
    pass_exit_code,
};
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::PolicyEvent;
/// The object format a repository hashes its blobs under.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
use monochromatic_waits_logs_and_checksums::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::Change;
use monochromatic_waits_logs_and_checksums::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::{
    AddedPath,
    Conclusion,
};
use monochromatic_waits_logs_and_checksums::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::Phase;
/// What:
///  The one function both the commit service and this preparation ask for the functions index path.
/// Why:
///  Both read and write the same file under the common Git directory,
///  and the library keeps that path where no folder of the program has to point at another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { functionsIndexPath } from '@monochromatic-dev/waits-logs-and-checksums';
/// ```
use monochromatic_waits_logs_and_checksums::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::functions_index_path;
use std::path::Path;

/// What the preparation reads that does not change between two preparations of one command.
pub struct PrepareInputs<'a> {
    /// The name of the commit's scratch directory under the Git directory.
    pub scratch_name: &'a str,
    /// Whether an empty commit is asked for.
    pub allow_empty: bool,
    /// The bytes of standard input when a pathspec file is read from it.
    pub standard_input: Option<&'a [u8]>,
    /// Whether this is the first preparation of the command,
    /// which says what a configuration warns about.
    pub first: bool,
    /// The change the first preparation captured,
    /// when the service sent the commit back because the branch moved:
    /// it is merged onto the branch as it is now,
    /// and the worktree is not read again.
    pub replay: Option<Retry<'a>>,
    /// The worktree records earlier attempts of this commit made,
    /// whose original bytes a retry keeps for the copy a policy raised.
    pub(crate) carried_worktree_records: &'a [AddedPath],
}

/// Prepares the commit once against the branch as it is now.
pub(crate) fn prepare<F: RepositoryFacts>(
    invocation: &CommitInvocation<'_>,
    checks: &mut ShippedChecks<F>,
    request: &StageRequest,
    inputs: &PrepareInputs<'_>,
) -> Result<Prepared, TransactionStop> {
    let context: &GitContext = invocation.context;
    let cwd: &Path = invocation.cwd;
    let region = invocation.region;
    // The stretches of this preparation, one name at each seam; the Git children inside them are taken out of their figures,
    //  because the step ledger records those apart (`commit_prepare_part_durations.rs`).
    let mut part: PreparePartClock = PreparePartClock::begin("layout");
    let setup: Preparation = read_the_setup(
        invocation,
        inputs.first,
        inputs.scratch_name,
        inputs.standard_input,
        &mut part,
    )?;
    // A commit that takes the index would take the entries of a merge that is not fully recorded yet, without its
    //  `MERGE_HEAD`; a commit of named paths builds on `HEAD` and takes none of them.
    if (setup.selection.mode == TransactionMode::Index || region.include)
        && setup
            .capture
            .layout
            .real_index_path
            .parent()
            .is_some_and(a_stopped_merge_waits)
    {
        return Err(TransactionStop::Message(String::from(
            "a conflicting merge is still being recorded in this worktree, and a commit that takes the index would take part of it: nothing was committed. Run the commit again, or commit named paths alone (git commit --message <message> -- <paths>).",
        )));
    }
    let retry: Option<&Retry<'_>> = inputs.replay.as_ref();
    let index_selection: IndexSelection<'_> = IndexSelection {
        mode: setup.selection.mode,
        pathspecs: setup.pathspecs.as_slice(),
        pathspec_file: setup.pathspec_file.as_deref(),
        pathspec_file_nul: region.pathspec_file_nul,
        stage_into_index: region.include,
        stage_tracked_changes: setup.selection.staged_all,
        base_revision: setup.base.as_str(),
    };
    part.next("stagedDeletions");
    if setup.named && retry.is_none() {
        // Before any private staging, so Git's "nothing to commit" or its force-add hint never stands in for the reason.
        //  The selection is asked as one thing, so a path a `--pathspec-from-file` names reaches this guard exactly as a
        //  path on the command line does (finding `commit-only/staged-deletion-worktree-present`).
        let present: Option<TransactionResult> = staged_deletion_ending(
            context,
            cwd,
            setup.capture.layout.repository_root.as_path(),
            setup.capture.layout.real_index_path.as_path(),
            setup.base.as_str(),
            &index_selection,
        )?;
        if let Some(ending) = present {
            return Ok(Prepared::Ended(ending));
        }
    }
    part.next("index");
    // What: the named worktree files the staging wrote into the private index in process, and the bytes each entry
    //  names, which the policies read instead of starting `git cat-file`.
    // Why:  those entries are what makes a named path a candidate before any `git add` runs, so the pass knows which
    //  of the paths the command names it corrects before anything else is staged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [wordMergeEvents, staged] = theCommitIndex(...);
    // ```
    let (word_merge_events, mut staged): (Option<PolicyEvent>, StagedNamedFiles) =
        match the_commit_index(invocation, &setup, &index_selection, retry, inputs.first)? {
            IndexBuilt::Ended(prepared) => return Ok(prepared),
            IndexBuilt::Ready {
                word_merge_events,
                staged,
            } => (word_merge_events, *staged),
        };
    part.next("interactive");
    // The bytes are captured now; a retry keeps the stamp of the capture it replays.
    let captured_at: u64 = match retry {
        Some(again) => again.captured.captured,
        None => capture_stamp(),
    };
    // A test removes the staged content here, between the writing and the reading by the policies.
    reach_service_phase(Phase::ServiceStaged)?;
    // What: The private index this command staged, asked at the start of every read that builds what the commit lands.
    //  Why: `git write-tree` answers with the empty tree for an index that is gone, and a listing against it names every path of
    //  the base as deleted, so a commit that read such a copy landed a tree that held nothing and reported success
    //  (`commit_index_listings.rs`, `the_private_index_or_refuse`). The commit's scratch tree can go while this command waits,
    //  because the service removes one it answered, a sweep takes an abandoned one, and an attempt that ended leaves its own; the
    //  person's index is never written by this command, so the sentence says what they still have. Each question stands where its
    //  own read starts, so no read is left after a question that a later loss can take the answer of.
    let commit_index: &Path = setup.indexes.commit_index.as_path();
    the_private_index_or_refuse(commit_index)?;
    if (region.interactive || region.patch) && retry.is_none() {
        prepare_interactive_selection(
            context,
            cwd,
            setup.indexes.commit_index.as_path(),
            setup.indexes.object_directory.as_path(),
            region.patch,
            &index_selection,
        )?;
    }
    part.next("conclusionState");
    // What: `the_ready_shape` reads the conclusion state and builds the record every ending of this preparation shares.
    // Why: a retry is compared against the state read here, and each ending needs the same pathspecs, reference and scratch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [shape, statePresent] = theReadyShape(invocation, setup, capturedAt);
    // ```
    let (shape, state_present): (ReadyShape, bool) =
        the_ready_shape(invocation, &setup, captured_at)?;
    // Files still unmerged when the commit names no paths: Git refuses here (`builtin/commit.c:348`, `refresh_cache_or_die`, which
    //  exits with "Committing is not possible because you have unmerged files"). The owner's rule is "Warn and finish the merge"
    //  (2026-11-03), so the working copy of each unmerged file is staged in the commit's private index, exactly as `git add` stages
    //  it, and the commit that follows is the one Git would have built for a resolved merge. The files are named in the warning.
    part.next("unmergedFiles");
    let (unmerged_files, left_out_deletions): (Vec<Vec<u8>>, Vec<Vec<u8>>) =
        setup.stage_unmerged_and_note_deletions(context, cwd)?;
    part.next("changedPaths");
    // A test removes the private index here, between the staging's own question and the change list below.
    reach_service_phase(Phase::ServiceChangedPathsRead)?;
    let named_paths: Vec<Vec<u8>> = named_paths_of_selection(context, cwd, &index_selection);
    let candidate_paths: Vec<Vec<u8>> = list_changed_index_paths(
        context,
        cwd,
        setup.indexes.commit_index.as_path(),
        setup.base.as_str(),
        setup.indexes.object_directory.as_path(),
    )?;
    if retry.is_none() {
        crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_named_worktree_entries_paths_git_would_rewrite::warn_unnamed_rewritten_files(
            context,
            cwd,
            setup.indexes.commit_index.as_path(),
            setup.indexes.object_directory.as_path(),
            setup.base.as_str(),
            named_paths.as_slice(),
            candidate_paths.as_slice(),
            staged.attribute_rules_changed,
        );
    }
    // Nothing to commit is Git's to say, and an amend or an empty commit that was asked for is not nothing.
    if candidate_paths.is_empty() && !inputs.allow_empty && !setup.amends {
        if retry.is_some() {
            // Commits that landed meanwhile hold everything this one changes.
            return Ok(Prepared::Ended(already_committed_result(
                setup.reference.short().spoken().as_str(),
            )));
        }
        let mut empty_ready: Box<Ready> = shape.by_git(
            setup.capture,
            Vec::new(),
            None,
            Vec::new(),
            invocation.arguments.to_vec(),
            setup.scratch,
        );
        empty_ready.named_paths = named_paths;
        empty_ready.left_out_deletions = left_out_deletions;
        return Ok(Prepared::Ready(empty_ready));
    }
    part.next("policies");
    // What: `the_policies` runs the checks over the commit's own index and hands back the checks the records are read through.
    // Why: a selection the person made leaves them read-only, and a policy that refused the commit decides the exit status here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [private, pass, changedPasses, changedPaths] = thePolicies(invocation, checks, request, setup, candidatePaths);
    // ```
    let (mut private, pass, changed_passes, changed_paths) = the_policies(
        invocation,
        checks,
        request,
        &setup,
        candidate_paths.as_slice(),
        &mut staged,
    )?;
    let code: i32 = pass_exit_code(pass.events.as_slice(), pass.end);
    if code != 0 {
        return Ok(Prepared::Ended(TransactionResult {
            events: pass.events,
            exit_code: code,
            landed_oid: None,
            uses_lfs: false,
        }));
    }
    part.next("worktreeRecords");
    let repository_root: &Path = setup.capture.layout.repository_root.as_path();
    let install = private.content.install_changes();
    // What: the object format the records' blob names are computed under, read from the name the capture took.
    // Why:  a record's original blob is computed here in process, and a name in the other format matches no
    //       entry, so every correction of such a repository would silently stay out of the worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const format = objectFormatFromName(setup.capture.layout.object_format);
    // ```
    let format: ObjectFormat = ObjectFormat::from_name(setup.capture.layout.object_format.as_str());
    // What: the commit a retry merges onto, when the branch moved to it and it is not the first attempt's base.
    // Why:  its tree holds the exact winning input, while its worktree copy may be a genuine edit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const winningCommit = retry && retry.captured.base !== setup.base ? setup.base : undefined;
    // ```
    let winning_commit: Option<&str> = match retry {
        Some(again) if again.captured.base.as_str() != setup.base.as_str() => {
            Some(setup.base.as_str())
        }
        _ => None,
    };
    let records: Vec<AddedPath> = selected_worktree_records_after_a_retry(
        context,
        cwd,
        repository_root,
        setup.indexes.commit_index.as_path(),
        format,
        install.as_slice(),
        inputs.carried_worktree_records,
    )?;
    // Corrections that removed every change leave nothing to commit: the copies are reconciled and the person is told.
    let eligible: bool = !install.is_empty()
        && !region.allow_empty
        && !setup.amends
        && !setup.selection.concludes_sequencer;
    part.next("treeCheck");
    if eligible && !setup.unborn {
        let intended: String = write_private_tree(
            context,
            cwd,
            setup.indexes.commit_index.as_path(),
            setup.indexes.object_directory.as_path(),
        )?;
        let base_tree: String = base_tree_of(context, cwd, setup.base.as_str())?;
        if base_tree == intended {
            return normalized(
                invocation,
                &setup.capture,
                setup.base.as_str(),
                &candidate_paths,
                records.as_slice(),
                winning_commit,
                &(pass.events, changed_passes, changed_paths),
            );
        }
    }
    // What: a merge commit names no copy, and a copy note never stops or changes the status of another commit.
    // Why:  a merge brings functions from a side branch rather than new code, and the note is a warning event on stderr.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copyNotes = conclusion === 'merge' ? [] : copiedFunctionNotes(...);
    // ```
    let copy_notes: Vec<String> = if setup.capture.layout.conclusion == Conclusion::Merge {
        Vec::new()
    } else {
        let main_index: std::path::PathBuf =
            functions_index_path(setup.capture.layout.common_dir.as_path());
        copied_function_notes(
            &mut private.content,
            &private.candidates,
            &mut private.facts,
            repository_root,
            candidate_paths.as_slice(),
            main_index.as_path(),
        )
    };
    part.next("changes");
    let mut events: Vec<PolicyEvent> = events_with_changed_summary(
        pass.events.clone(),
        changed_passes,
        changed_paths.as_slice(),
    );
    for message in copy_notes {
        events.push(PolicyEvent::Warning {
            code: COPIED_FUNCTION_WARNING_CODE,
            message,
        });
    }
    events.extend(word_merge_events);
    let changes: Option<Vec<Change>> =
        if setup.config_native || setup.unborn || setup.detached || state_present {
            None
        } else {
            // The change list the service builds the commit from asks at its own start, as the paths listing before it does.
            the_private_index_or_refuse(setup.indexes.commit_index.as_path())?;
            changes_of(context, cwd, &setup.indexes, setup.base.as_str())?
        };
    let forced: bool =
        setup.config_native || setup.unborn || setup.detached || state_present || changes.is_none();
    // A commit of named paths leaves the merge or cherry-pick whose state it does not conclude in progress.
    let conclusion_kind: Conclusion = setup.capture.layout.conclusion;
    let leaves_open: Option<Conclusion> =
        if setup.named && matches!(conclusion_kind, Conclusion::Merge | Conclusion::CherryPick) {
            Some(conclusion_kind)
        } else {
            None
        };
    let mut ready: Box<Ready> = shape.by_git(
        setup.capture,
        events,
        changes,
        records,
        pass.arguments.clone(),
        setup.scratch,
    );
    ready.named_paths = named_paths;
    ready.winning_commit = winning_commit.map(str::to_owned);
    ready.needs_native = forced;
    // A path in conflict that the commit takes is committed with the bytes the worktree holds, markers included.
    for path in setup.unmerged_before {
        if candidate_paths.contains(&path) {
            ready.committed_conflicted.push(path);
        }
    }
    ready.committed_conflicted.extend(unmerged_files);
    ready.left_out_deletions = left_out_deletions;
    ready.leaves_open = leaves_open;
    return Ok(Prepared::Ready(ready));
}

/// Controls for the staging start of unmerged files.
#[cfg(test)]
#[path = "service_prepare_tests.rs"]
mod tests;
