//! What:
//!  One round of an isolated merge:
//! the command it is asked to complete,
//! the branch as it is now,
//! the settings and the paths it changes,
//! the checks that stop it before anything is written,
//! the merge tree over those paths,
//! and the writes it hands on.
//! Why:
//!   `merge_isolation.rs` holds the entry every merge comes through and the loop that makes a round
//!  again when the branch moved;
//! a round is a job of its own,
//! and it is a file of its own so both stay inside the code-line limit.
//!  Every check of this round stops the merge before the first byte is written,
//! and the writes themselves are the last step it hands on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = await attemptRound({ input, edited }); // throws Bail
//! ```

/// Import the look for a setting that moves the ref store to a path,
/// and its refusal.
/// What:
///  Two functions of this package.
/// Why:
///  A merge the wrapper makes is refused under such a setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { movedRefStore, movedRefStoreRefusal } from './the-ref-store-a-setting-moves-to-a-path';
/// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_ref_store_a_setting_moves_to_a_path::{
    moved_ref_store,
    moved_ref_store_refusal,
};
/// Names and sets of unsaved work.
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
/// Diagnostics for the log.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// Reading an environment value.
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value;
/// The directory a merge would replace with a file,
/// and the sentence that stops the merge instead.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_a_directory_the_merge_replaces::{
    a_directory_the_merge_would_replace,
    the_line,
};
/// The merge that is open in this checkout.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_a_merge_that_is_open::AnOpenMerge;
/// The paths a merge that writes or deletes them would discard.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_dirty_paths::dirty_paths;
/// The files set back to an earlier commit that the merge keeps whole.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_stale_branch_paths::paths_kept_whole;
/// The runner of a question asked at the top of the work tree.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_apply_at_the_worktree_top::rooted;
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::KeptStalePath;
/// The questions an isolated merge asks Git.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::{
    GitAnswerFailure,
    Session,
    lines_of,
    read_config,
    read_fetch_head,
};
/// The paths a merge changes whose edit Git's status does not show.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_marks_the_status_hides::paths_the_status_hides;
/// The merge tree of an isolated merge,
/// and the word-level second pass over its conflicts.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_merge_tree::{
    TheCheckout,
    merge_tree,
};
/// The stopped merge beside staged files,
/// and its ending as the round's.
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::merge_isolation_round_stop_beside_staged_files::stop_as_git_does;
/// The merge messages.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_message::describe_merge_source;
/// The merge another command left open in this checkout,
/// the bounded wait for it,
/// and the checks that this merge may not write under it.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_open_merge::the_merge_that_outlasted_its_wait;
/// The wait for an open merge before a command this wrapper forwards to native Git.
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::merge_isolation_round_waiting_for_a_forwarded_command::wait_before_a_forwarded_command;
/// Recovery of the merges a dead process left,
/// Making a saved merge again on a target that moved.
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merges_made_again_on_a_moved_target::recover_dead_merges_after_making_saved_ones_again;
/// The wait for another merge that is installing in this worktree.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_install_guard_waiting::wait_for_an_install_before_the_round;
/// What one round writes of its merge once its paths are judged.
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::merge_isolation_round_writes::write_the_rounds_merge;
/// The checks that follow the merge tree and its version rises.
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::merge_isolation_round_tree_checks_after_the_rises::{
    TheTreeChecks,
    TreeChecksAfterTheRises,
    tree_checks_after_the_rises,
};
/// The values an isolated merge passes between its steps,
/// the command's own ending,
/// and the markers of other operations in progress.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    IN_PROGRESS_MARKERS,
    IsolatedMerge,
    IsolatedMergeInput,
    MergeConfig,
    TAG,
    refused,
};
/// The command-line reading.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_options::{
    FastForwardChoice,
    MergeShape,
    ParsedMerge,
    parse_merge_shape,
};
/// The two questions a finish asks about the terminal before it ends an operation Git left stopped.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_finish::{
    editor_would_open,
    stdin_and_stdout_are_one_terminal,
};
/// The word-level second pass over the conflicts of the merge tree,
/// and the files it merged.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_verdicts::Merged;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::paths_a_dirty_worktree_holds::{
    diff_paths,
    overlapping_paths,
};
/// Real Git.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
};
/// The repository shape.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
/// Owned operating-system text (sibling `&OsStr` borrows it),
/// which a Git start's arguments are.
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path.
use std::path::Path;
/// What:
///  One round of the attempt:
/// everything from the recovery of dead merges to the application,
/// on the branch as it is now.
/// Why:
///   A round that finds the branch moved by the time it applies ends with the checkout as it was,
/// and the next round starts from the new head.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function attemptRound(input): Promise<IsolatedMerge>; // throws Bail
/// ```
pub(crate) fn attempt_round(
    input: &IsolatedMergeInput<'_>,
    edited: &mut Option<Vec<u8>>,
) -> Result<IsolatedMerge, Bail> {
    if !input.command.is_builtin() || input.command.word() != b"merge" {
        return Err(Bail::Forward(None));
    }
    let (git_dir, root, common_dir): (&Path, &Path, &Path) = match input.identity {
        WorktreeIdentity::MainWorktree {
            git_dir,
            worktree_root,
            common_dir,
            ..
        }
        | WorktreeIdentity::LinkedWorktree {
            git_dir,
            worktree_root,
            common_dir,
            ..
        } => (
            git_dir.as_path(),
            worktree_root.as_path(),
            common_dir.as_path(),
        ),
        _ => return Err(Bail::Forward(None)),
    };
    // What: a saved merge whose target moved is made again before recovery reads its record.
    // Why:  recovery in this command would otherwise never get it made again (issue 7290).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // recoverDeadMergesAfterMakingSavedOnesAgain(input, gitDir, root, commonDir);
    // ```
    if crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::asks_for_help::asks_for_help(b"merge", input.command.region()) {
        return Err(Bail::Forward(None));
    }
    recover_dead_merges_after_making_saved_ones_again(input, git_dir, root, common_dir)?;
    wait_for_an_install_before_the_round(git_dir)?;
    let session: Session = Session {
        context: GitContext {
            real_git: input.real_git.to_path_buf(),
            overlay: input.overlay.to_vec(),
            global_prefix: input.command.arguments[..input.command.subcommand_index].to_vec(),
            // The merge message passes through `git stripspace` and `git fmt-merge-msg` as input.
            common_dir: Some(common_dir.to_path_buf()),
            step_record: CurrentStepRecord::nothing(),
        },
    };
    // What: The same questions, asked at the top of the work tree.
    // Why:  The options typed before `merge` lead there already, and a relative `-C` would be applied a second time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const atTheTop = { ...session.context, globalPrefix: [] };
    // ```
    let at_the_top: GitContext = rooted(&session.context);
    if let Err(reason) =
        crate::what_a_landed_commit_owes_the_index::owed_index_settle_before_a_command::settle_owed_index_updates(
            &at_the_top,
            root,
            git_dir,
            git_dir.join("index").as_path(),
        )
    {
        debug(
            TAG,
            format!("the landed commit's owed update was not settled first: {reason}").as_str(),
        );
    }

    let held_ahead: Option<crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held> = held_commit_waiting_for_this_branch(&session, git_dir);
    let shape: MergeShape = match parse_merge_shape(input.command.region()) {
        ParsedMerge::Supported(found) => found,
        ParsedMerge::Unsupported(reason) => {
            debug(
                TAG,
                format!("native Git runs this merge: {reason}").as_str(),
            );
            wait_before_a_forwarded_command(input.command.region(), &session, git_dir);
            return Err(Bail::Forward(None));
        }
    };
    let Some(reference) = shape.reference.to_str().map(String::from) else {
        // What: a merge whose one commit word is not UTF-8 text is handed to native Git, and it waits first like every
        //       other command this wrapper cannot complete.
        // Why:  this reader reads such a word as the merge's commit, and turning it into a text reference is the one
        //       step it cannot take; beside an open merge native Git refused it at once with status 128, which is the
        //       state the owner's answer of 2026-12-04 removes for every form a merge can be typed in.
        wait_before_a_forwarded_command(input.command.region(), &session, git_dir);
        return Err(Bail::Forward(None));
    };
    // What: the merge another command left open in this checkout is waited for before this one reads anything.
    // Why:  native Git refuses every merge of a checkout that holds unmerged files, and that merge's commit moves the
    //       branch this one would be computed on (`merge_isolation_open_merge.rs`).
    let open_merge: Option<AnOpenMerge> =
        the_merge_that_outlasted_its_wait(reference.as_str(), &session, git_dir);
    for name in IN_PROGRESS_MARKERS {
        if git_dir.join(name).exists() {
            // The merge that is open is this command's to save, and it was waited for above; every other operation in
            //  progress is native Git's to report.
            if open_merge.is_some() && *name == "MERGE_HEAD" {
                continue;
            }
            return Err(Bail::Forward(None));
        }
    }
    // Exit 1 means another session has staged work, 0 means the index equals `HEAD`; the merge is completed here in both
    //  cases, because native Git's merge stashes first (`git stash create`), dies when `index.lock` is held, and moves the
    //  branch only after it changed the checkout. What native Git does better stays its own: a conflict that the person
    //  resolves in the worktree, and an overlap with unsaved work, which it words itself.
    let staged: GitOutput = session.run(&["diff-index", "--cached", "--quiet", "HEAD", "--"])?;
    let staged_work: bool = match staged.code {
        Some(1) => true,
        Some(0) => false,
        _ => return Err(Bail::Forward(None)),
    };
    // The value as text, with bytes that are not text replaced; `.map` takes the two steps by path.
    let auto_edit: Option<String> = environment_value(input.environment, "GIT_MERGE_AUTOEDIT")
        .as_deref()
        .map(std::ffi::OsStr::to_string_lossy)
        .map(std::borrow::Cow::into_owned);
    // `-m` gives the message and `--no-edit` declines the editor; without either a terminal opens one. The decision is
    //  only taken here: a merge whose paths hold the person's own work is this command's, whether an editor opens or not.
    let opens_editor: bool = shape.message.is_none()
        && !shape.no_edit
        && editor_would_open(auto_edit.as_deref(), stdin_and_stdout_are_one_terminal())
            .unwrap_or(true);
    let config: MergeConfig = read_config(&session).map_err(GitAnswerFailure::into_message)?;
    if config.deferred {
        return Err(Bail::Forward(None));
    }
    // `FETCH_HEAD` is the merge of a pull: the one head the file lists for merging, and the file's lines name it in the message.
    let fetched: Option<(String, String)> = if reference == "FETCH_HEAD" {
        Some(read_fetch_head(git_dir)?)
    } else {
        None
    };
    let target_spec: String = match &fetched {
        Some((oid, _)) => format!("{oid}^{{commit}}"),
        None => format!("{reference}^{{commit}}"),
    };
    let both = session.run(&["rev-parse", "HEAD^{commit}", target_spec.as_str()])?;
    let ids: Vec<String> = lines_of(&both);
    if both.code != Some(0) || ids.len() != 2 {
        return Err(Bail::Forward(None));
    }
    let (head, target): (&str, &str) = (ids[0].as_str(), ids[1].as_str());
    let bases: Vec<String> = lines_of(&session.run(&["merge-base", "--all", head, target])?);
    let fast_forwardable: bool = bases.len() == 1 && bases[0] == head;
    if bases.len() == 1 && bases[0] == target {
        return Err(Bail::Forward(None));
    }
    if bases.is_empty() && !shape.allow_unrelated_histories {
        return Err(Bail::Forward(None));
    }
    let merge_commit_wanted: bool = match shape.fast_forward {
        FastForwardChoice::Never => true,
        FastForwardChoice::Allowed => false,
        FastForwardChoice::Default => config.fast_forward == Some(false),
    };
    // A path either side changed is a path a merge of the two writes, so these are the merge's own paths before its tree exists.
    let touched: Vec<Vec<u8>> = diff_paths(
        session
            .run(&[
                "diff-tree",
                "-r",
                "--name-only",
                "-z",
                "--no-renames",
                head,
                target,
            ])?
            .stdout
            .as_slice(),
    );
    // A directory standing where the merge writes a file is the person's own work, and Git's update of the checkout deletes
    //  everything in it: measured, an untracked `a.txt/nested/file.txt` and a staged one both went with the directory, the
    //  staged one with its index entry. No layer of the carry can hold a directory, so the merge stops here, before the
    //  first byte of the worktree, the index or the branch changes (`SPEC.md`, "A directory that stands where the merge puts a file").
    if let Some(found) = a_directory_the_merge_would_replace(
        &session.context,
        root,
        head,
        target,
        touched.as_slice(),
    )
    .map_err(Bail::from)?
    {
        return Err(refused(1, the_line(reference.as_str(), &found)));
    }
    if config.fast_forward_only && shape.fast_forward == FastForwardChoice::Default {
        return Err(Bail::Forward(None));
    }
    if fast_forwardable && !merge_commit_wanted {
        return Err(Bail::Forward(None));
    }
    // From here the wrapper makes the merge itself,
    //  where a conflict beside staged work is stopped from a Git directory of its own: a ref store at a path would be
    //  written from there (issue 7270). A fast-forward is Git's own and was handed on by the lines before.
    if let Some(moved) = moved_ref_store(common_dir, input.environment) {
        return Err(refused(
            2,
            moved_ref_store_refusal(&moved, "merge", input.real_git),
        ));
    }
    let description: Option<String> = if shape.message.is_some() {
        None
    } else if let Some((_, lines)) = fetched {
        Some(lines)
    } else {
        let full_name: String =
            session.text(&["rev-parse", "--symbolic-full-name", reference.as_str()])?;
        Some(
            describe_merge_source(reference.as_str(), full_name.as_str(), target)
                .ok_or(Bail::Forward(None))?,
        )
    };
    // What: the repository the command line named, as the location Git answered names it.
    // Why:  a read or a pass that starts Git at the top of the work tree finds a Git directory beside that tree only when
    //       the repository is named, and the invocation's own `--git-dir` does not reach there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repository = ofIdentity(input.identity);
    // ```
    let repository: Vec<OsString> =
        crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::repository_selection::of_identity(input.identity);
    // The paths whose own work the merge would write over: everything Git's status reports, untracked files included, because
    //  a merge that adds a path an untracked file stands at is refused by Git too, and the ignored untracked files of the
    //  person's, which no status lists and which the merge overwrites without a word. They are read once here, before the merge
    //  tree exists. Whether the checkout holds any of the paths the merge touches is what decides that a conflict of the merge
    //  itself is resolved here rather than handed to native Git: its merge refuses such a checkout outright
    //  (`SPEC.md`, "Merges and commits never fail", "Carry edits forward").
    let mut dirty: Vec<Vec<u8>> =
        dirty_paths(&session, root, touched.as_slice(), repository.as_slice())?;
    // Git's status reads an entry marked assume-unchanged or skip-worktree as one not to compare, so an edit there is work the
    //  person's, listed here so the capture carries it and Git's own update of the checkout never meets it unjudged.
    dirty.extend(paths_the_status_hides(
        &session.context,
        root,
        touched.as_slice(),
    )?);
    let in_the_way: Vec<Vec<u8>> = overlapping_paths(dirty.as_slice(), touched.as_slice());
    let carrying: bool = !in_the_way.is_empty();
    // A merge that would open an editor is native Git's while the checkout holds nothing the merge would write over:
    //  it performs the merge itself and then opens the editor. Over the person's own work it cannot run at all, because
    //  it refuses such a checkout before the editor opens (`doc/planning/cli-git-merge-with-staged-index.md`), so the
    //  merge is completed here and the editor is opened here, on the message the merge would carry (`SPEC.md`, "A merge
    //  whose paths hold the person's own work carries it forward").
    // A merge another command left open makes the checkout unusable for native Git exactly as the person's own work in
    //  these paths does: its merge refuses the checkout before it opens anything, so what is judged here is judged here for
    //  both (`judging_here`).
    let main_checkout: bool = matches!(input.identity, WorktreeIdentity::MainWorktree { .. });
    let judging_here: bool = carrying || open_merge.is_some() || main_checkout;
    if opens_editor && !staged_work && !judging_here {
        return Err(Bail::Forward(None));
    }
    let kept_stale_paths: Vec<KeptStalePath> =
        paths_kept_whole(&at_the_top, root, head, target, in_the_way.as_slice());
    // The merge tree and the word pass over its conflicts run at the top of the work tree too, so the same pair is
    //  carried there.
    let computed: Result<(String, Vec<Merged>), Bail> = merge_tree(
        &session,
        &shape,
        (head, target, reference.as_str()),
        (common_dir, root, input.environment),
        repository.as_slice(),
        &TheCheckout {
            clean_for_native: !staged_work && !carrying && open_merge.is_none(),
            main_checkout,
            in_the_way: in_the_way.as_slice(),
            open_merge: open_merge.is_some(),
        },
    );
    // A conflict beside staged files the merge does not write stops in the worktree as Git stops one.
    if let Err(Bail::StopAsGitDoes(second_pass)) = computed {
        return stop_as_git_does(
            input,
            &session.context,
            (git_dir, root, common_dir),
            (head, target, reference.as_str()),
            second_pass,
        );
    }
    let (tree, second_pass_files): (String, Vec<Merged>) = computed?;
    let tree_checks: TreeChecksAfterTheRises = tree_checks_after_the_rises(&TheTreeChecks {
        session: &session,
        root,
        git_dir,
        common_dir,
        head,
        tree: tree.as_str(),
        touched: touched.as_slice(),
        reference: reference.as_str(),
        write_corrections: input.write_corrections,
        repository: repository.as_slice(),
        open_merge: open_merge.as_ref(),
    })?;
    let raised_tree: String = tree_checks.raised_tree;
    let overlap: Vec<Vec<u8>> = tree_checks.overlap;
    return write_the_rounds_merge(
        input,
        &session,
        &shape,
        &config,
        (head, target, reference.as_str()),
        (git_dir, root),
        raised_tree.as_str(),
        description,
        overlap.as_slice(),
        opens_editor,
        edited,
        second_pass_files.as_slice(),
        open_merge.as_ref(),
        kept_stale_paths.as_slice(),
        held_ahead.as_ref(),
    );
}

/// What:
///  The earlier held commit of the branch this merge is made on that still waits for a lock,
///  after settling every held commit of the worktree in batch order.
/// Why:
///  A merge must never read the branch and land before a held commit of that branch,
///  and settling first lets a held commit whose lock is gone land on the branch the merge then reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function heldCommitWaitingForThisBranch(session, gitDir): Held | undefined {
///   const branch = symbolicRefHead(session); if (!branch) return undefined;
///   for (const [earlier, outcome] of all(session.context, gitDir, Clearing.Proved)) {
///     if (earlier.reference !== branch) continue;
///     if (outcome.kind === 'waitsForLocks') return { ...earlier, locks: outcome.locks };
///   }
///   return undefined;
/// }
/// ```
fn held_commit_waiting_for_this_branch(
    session: &Session,
    git_dir: &Path,
) -> Option<crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held>{
    let named: GitOutput = session.run(&["symbolic-ref", "--quiet", "HEAD"]).ok()?;
    if !named.succeeded() {
        return None;
    }
    let branch: String = String::from_utf8_lossy(named.stdout.as_slice())
        .trim()
        .to_owned();
    let (settled, _damaged) = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all(
        &session.context,
        git_dir,
        crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle_what_stands_in_the_way::Clearing::Proved,
    );
    for (earlier, outcome) in settled {
        if earlier.reference.bytes() != branch.as_bytes() {
            continue;
        }
        if let crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::WaitsForLocks(locks) = outcome {
            let mut held = earlier;
            held.locks = locks;
            return Some(held);
        }
    }
    return None;
}

/// Boolean settings,
/// the editor choice and the markers of other operations,
/// which need no repository.
#[cfg(test)]
#[path = "merge_isolation_tests.rs"]
mod tests;

/// The settings,
/// the staged-work check and the first decisions of an attempt,
/// each in a real repository.
#[cfg(test)]
#[path = "merge_isolation_repository_tests.rs"]
mod repository_tests;
