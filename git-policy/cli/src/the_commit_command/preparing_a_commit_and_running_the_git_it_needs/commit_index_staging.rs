//! What:
//!  The staging of one selection into the private commit index:
//!  the copy of the index this preparation read,
//!  the reset to the base an explicit-path commit needs,
//!  and the `git add` that stages the selected paths.
//! Why:
//!  The copies and the staging are one step,
//!  and the refresh of the private index is the other one (`initialize_commit_index`).
//!  The real index is read one time here and both copies are written from those bytes,
//!  so a staging that lands in the real index between the read and the copies reaches neither of them;
//!  a copy keeps the real index's stat data,
//!  so the scratch commit does not read and hash the whole worktree inside its own ceiling.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const index = await readIndexOnce(realIndex);
//! await index.writeCopy(capturedIndex);
//! await git(['add', '--all', ...selection], { index: commitIndex });
//! ```

/// The note of how each build was made,
/// which the commit's timing record takes.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_index_builds::{
    IndexBuildKind,
    note_index_build,
};
/// The bytes of the index this preparation read,
///  and the failure a read or a copy reports.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_bytes::{
    IndexBytes,
    copy_index_failure,
};
/// The two questions of the private index this step asks before its Git starts.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_checks::{
    carry_selected_staged_additions,
    index_equals_base,
};
/// How an index's bytes may seed an explicit-path commit,
/// and the copy a reset to a tree follows.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_copying::{
    PrivateIndexSeed,
    seed_of_index_bytes,
    write_index_for_reset,
};
/// The one in-process entry write that makes the named files candidates before `git add` stages anything.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_named_worktree_entries::{
    StagedNamedFiles,
    write_named_worktree_entries,
};
/// The one Git start of a private-index step.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_index_private_git::private_git;
/// The selection a commit names:
///  its mode,
///  the paths it stages and the pathspec file they may come from.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_selection::IndexSelection;
/// Why the private staging of the selection ended,
/// so a pathspec the caller named and Git refused is reported as the caller's input error.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_selection_staging_failure::SelectionStagingFailure;
/// The selection's own elements,
///  read as the paths one command line spells them.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_selection_staging_selection::{
    Selected,
    selection_items,
};
/// The private index and object store a commit's preparation selects,
///  and the request builder of its Git starts.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::private_index_request::{
    CaptureIndexes,
    indexed_request,
};
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git_checked;
/// The transaction Git wrapper:
///  the context a step runs in,
///  the request it is asked with,
///  and the start that requires success.
/// The request with its pathspecs declared the wrapper's own.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments_pathspec_modes::own_pathspecs;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
/// Commit selection mode of the transaction.
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::TransactionMode;
/// `Path` is a borrowed filesystem path.
use std::ffi::OsString;
use std::path::Path;
/// What:
///  Copies the index this preparation read into the private commit index and stages the selection into it,
/// in the order the selection mode needs.
/// Why:
///   The copies and the staging are one step,
/// and the refresh of the private index is the other one,
/// after it
/// (`initialize_commit_index`).
/// `real_index_present` is asked by the caller before it makes an empty index for a repository that has none,
/// because the file exists by the time this runs.
///  `worktree_root` is the top Git answered for the invocation,
///  which is the worktree the staging's relative pathspecs are read from
/// (`commit_selection_staging.rs`,
/// `pathspec_base`).
///  The real index is read one time here,
///  and both of the copies below and the seed decision are made from those bytes,
///  so a staging that lands in the real index between this read and the copies reaches neither of them.
///  A copy is written even when the seed is the base alone,
///  because the landing compares the person's index against the state this commit saw.
///  The copy is written from the bytes one read returned,
///  so neither of them can hold a state the real index reached afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const index = await readIndexOnce(realIndex); await index.writeCopy(capturedIndex); await git(['add', '--all', ...selection], { index: commitIndex });
/// ```
pub(crate) fn stage_into_the_private_index(
    context: &GitContext,
    cwd: &Path,
    worktree_root: &Path,
    source: &Path,
    real_index_present: bool,
    indexes: &CaptureIndexes,
    selection: &IndexSelection,
) -> Result<StagedNamedFiles, SelectionStagingFailure> {
    // What:
    //  The one read of the source index every private copy of this commit is written from.
    // Why:
    //  A copy that read its own source again cost a second and a third read of the same megabytes, and the copy of a
    //  file this process had just written waited seconds inside the kernel under this host's write pressure
    //  (`doc/planning/cli-git-commit-latency-under-many-agents.md`).
    //  The source is the person's index, or the empty index this preparation wrote beside the copies for a repository
    //  that has none yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = await IndexBytes.read(source);
    // ```
    let index: IndexBytes = IndexBytes::read(source).map_err(copy_index_failure)?;
    index
        .write_copy(indexes.captured_index.as_path())
        .map_err(copy_index_failure)?;
    if selection.mode == TransactionMode::Index {
        index
            .write_copy(indexes.commit_index.as_path())
            .map_err(copy_index_failure)?;
        // The commit's index is a copy of the real one, so its entries carry the stat data a real index had to keep.
        note_index_build(IndexBuildKind::First, real_index_present);
        if selection.stage_tracked_changes {
            // Whole-tree update of tracked paths, exactly what `commit -a` stages, captured once at invocation. The
            // pathspec is `:/`, one the wrapper wrote, so every pathspec mode the caller set is removed from this start:
            // literal mode would read it as a file name and stage nothing, and two glob modes at once make Git refuse it
            // and fail the commit.
            let staged: GitRequest = own_pathspecs(indexed_request(
                context,
                cwd,
                &["add", "--update", "--", ":/"],
                Some(indexes.commit_index.as_path()),
                Some(indexes.object_directory.as_path()),
            ));
            run_git_checked(context, &staged)?;
        }
        if !selection.stage_into_index {
            return Ok(StagedNamedFiles::none());
        }
    } else {
        // Starts from a copy of the real index and resets it to the base, as Git's own partial commit does, so every
        // entry the base shares with the real index keeps its cached stat data. A `read-tree` into a fresh index
        // leaves every entry without stat data, and the shadow `git commit` then reads and hashes every file of the
        // worktree to refresh it (measured: 2.9 s against 6 ms on a 20 000-file checkout,
        // `doc/planning/cli-git-commit-timeouts.md`).
        // The copy also keeps assume-unchanged and skip-worktree marks, and `git add --all` then skips or refuses a
        // marked file the commit named, so an index with such a mark (or one this crate cannot read) is built the
        // slower way, from the base alone. An intent-to-add entry carries no stat data and stops nothing: the copy is
        // made, the marks it holds are cleared, and the reset below writes the base's own entry at each of those paths,
        // replaces a mark whose mode or object name differs and drops one the base does not hold
        // (`write_index_for_reset`).
        let seed: PrivateIndexSeed = seed_of_index_bytes(index.bytes());
        // A private index built without the real index's stat data makes the scratch commit hash every file (233 MB of LFS content
        //  here), so which way it was built goes into the commit's timing record, which is written on every commit.
        note_index_build(IndexBuildKind::First, seed.keeps_stat_data());
        if seed != PrivateIndexSeed::Base {
            write_index_for_reset(
                context,
                cwd,
                &index,
                indexes.commit_index.as_path(),
                indexes.object_directory.as_path(),
                &seed,
                selection.base_revision.len(),
            )?;
        }
        // An index that already holds exactly the base has nothing for `read-tree --reset` to remove and no staged addition
        // to carry, and the copy keeps everything the reset would have kept (the stat data and the extensions), so the Git
        // start and the rewrite of the whole index are saved. Only the in-process readers can say so; a question they leave
        // to Git is answered by the slow way below, never by one more Git start here.
        // An index holding an intent-to-add entry never takes it: the reset has work to do at those paths, and the
        // additions they name have to be carried, or a force-added ignored file the selection names stays out of the
        // commit where native Git records it (`commit_index_copying.rs`).
        if seed == PrivateIndexSeed::Copy
            && index_equals_base(context, cwd, indexes, selection.base_revision)
        {
            return stage_the_named_files(context, cwd, worktree_root, indexes, selection);
        }
        let mut read_tree: Vec<String> = vec![String::from("read-tree")];
        if seed != PrivateIndexSeed::Base {
            read_tree.push(String::from("--reset"));
        }
        read_tree.push(selection.base_revision.to_string());
        private_git(
            context,
            cwd,
            indexes.commit_index.as_path(),
            indexes.object_directory.as_path(),
            &read_tree,
        )?;
        carry_selected_staged_additions(context, cwd, indexes, selection)?;
    }
    if selection.mode != TransactionMode::ExplicitPath {
        // Every other mode stages its selection the way it always did, and answers with nothing here.
        crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_selection_staging::add_selected_paths(
            context,
            cwd,
            worktree_root,
            indexes,
            selection,
        )?;
        return Ok(StagedNamedFiles::none());
    }
    return stage_the_named_files(context, cwd, worktree_root, indexes, selection);
}

/// What:
///  Stages the selection's named files as their worktree bytes in process,
///  which makes them candidates before any `git add` runs,
///  and answers with the elements it took.
/// Why:
///   A pass can propose a correction only for a path the private index holds against the recorded base,
///  so a commit that names its files knew no correction until `git add` had staged all of them.
///  An element that names a directory,
///  a pattern or a pathspec mode is Git's to match and leaves the whole route to the start that answered before,
///  as does any other decline this reader takes
///  (`commit_index_named_worktree_entries.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const items = selectionItems(selection); return Selected.Items === items.kind ? writeNamedWorktreeEntries(...) : StagedNamedFiles.none();
/// ```
pub(crate) fn stage_the_named_files(
    context: &GitContext,
    cwd: &Path,
    worktree_root: &Path,
    indexes: &CaptureIndexes,
    selection: &IndexSelection,
) -> Result<StagedNamedFiles, SelectionStagingFailure> {
    if selection.mode != TransactionMode::ExplicitPath {
        return Ok(StagedNamedFiles::none());
    }
    let Selected::Items(items) = selection_items(selection) else {
        // What: a selection this reader cannot take as elements is staged by the start that staged it before, whole.
        // Why:  a pathspec file Git must read, and an empty one, are the caller's own words and only Git reads them,
        //  so a refusing path in such a file must reach the finding that names it, and an empty one must commit nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (items.kind !== 'items') { await addSelectedPaths({...selection}); return StagedNamedFiles.none(); }
        // ```
        crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_selection_staging::add_selected_paths(
            context,
            cwd,
            worktree_root,
            indexes,
            selection,
        )?;
        return Ok(StagedNamedFiles::none());
    };
    let elements: Vec<&OsString> = items.iter().collect();
    let staged: StagedNamedFiles = write_named_worktree_entries(
        context,
        cwd,
        indexes.commit_index.as_path(),
        indexes.captured_index.as_path(),
        indexes.object_directory.as_path(),
        elements.as_slice(),
    );
    // What: a selection this route took nothing from is staged by the start that staged it before, whole.
    // Why:  an element that names a directory, a pattern, a pathspec mode or a path the index holds no entry at leaves
    //  the route entirely,
    //  and nothing at all may be staged then: a commit of a directory would land no file, and a path an ignore rule
    //  covers would never reach the refusal that names it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!staged.isTaken()) { await addSelectedPaths({...selection}); return StagedNamedFiles.none(); }
    // ```
    if !staged.is_taken() {
        crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_selection_staging::add_selected_paths(
            context,
            cwd,
            worktree_root,
            indexes,
            selection,
        )?;
        return Ok(StagedNamedFiles::none());
    }
    // What: the elements this route left, staged by the start that staged the whole selection before, and before the
    //  policies read the candidates.
    // Why:  a link, an executable file, a submodule and a path the worktree no longer holds are modes only Git answers,
    //  and each must be a candidate too: a policy that corrects one of those today still corrects it.
    //  A selection whose every element this route took starts nothing here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = indexSelectionOf(selection, staged.untaken()); await addSelectedPaths({...rest});
    // ```
    let untaken: Vec<usize> = staged.untaken();
    let mut normal_positions: Vec<usize> = Vec::new();
    let mut renormalize_positions: Vec<usize> = Vec::new();
    for at in untaken {
        if staged.renormalize.contains(&at) {
            renormalize_positions.push(at);
        } else {
            normal_positions.push(at);
        }
    }
    let rest: Vec<OsString> = elements_at(selection, normal_positions.as_slice());
    let remainder: IndexSelection<'_> = IndexSelection {
        pathspecs: rest.as_slice(),
        ..*selection
    };
    crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_selection_staging::add_selected_paths(
        context,
        cwd,
        worktree_root,
        indexes,
        &remainder,
    )?;
    if !renormalize_positions.is_empty() {
        let renormalize_rest: Vec<OsString> =
            elements_at(selection, renormalize_positions.as_slice());
        let renormalize_selection: IndexSelection<'_> = IndexSelection {
            pathspecs: renormalize_rest.as_slice(),
            ..*selection
        };
        crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_selection_staging::add_renormalized_selected_paths(
            context,
            cwd,
            indexes,
            &renormalize_selection,
        )?;
    }
    return Ok(staged);
}

/// What:
///  The selection's elements at these positions,
///  in the selection's order.
/// Why:
///   A start that stages only some of the command line's names reaches Git with the same words it had,
///  minus the paths
///  whose entry is already written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rest = items.filter((_, at) => positions.includes(at));
/// ```
pub(crate) fn elements_at(
    selection: &IndexSelection<'_>,
    positions: &[usize],
) -> Vec<OsString> {
    let Selected::Items(items) = selection_items(selection) else {
        return Vec::new();
    };
    let mut rest: Vec<OsString> = Vec::with_capacity(positions.len());
    for at in positions {
        if let Some(item) = items.get(*at) {
            rest.push(item.clone());
        }
    }
    return rest;
}
