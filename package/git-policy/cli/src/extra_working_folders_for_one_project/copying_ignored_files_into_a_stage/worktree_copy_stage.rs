//! What:
//!  The private,
//! validated copy of one source's ignored state,
//!  staged in a mode-`0700` directory beside a destination worktree.
//! Why:
//!  The stage sits on the destination's filesystem,
//! so a file clone stays local and the install is a rename or a link.
//!  The source is copied entry by entry and compared again at the end,
//!  so a source that changed during the copy never reaches the destination.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const snapshot = await stageIgnoredSnapshot({ sourceRoot, destinationRoot, registeredRoots, gitPath });
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_ceiling::CopyCeiling;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::{
    WorktreeCopyError,
    raw_failure,
    raw_failure_of,
    wrap_raw,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_manifest::{
    FileStamp,
    LeftOut,
    WorktreeCopyEntry,
    collect_pruned_manifest,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_prune::Prune;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::{
    filesystem_path,
    shown_repository_path,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_selection::{
    CopySelection,
    select_roots,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_settling::{
    Settled,
    SettlingRequest,
    settle_the_copy,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_file_copying::{
    create_private_tree,
    try_clone,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_leaf_copying::{
    CopiedManifest,
    copy_manifest_entries_with,
    copy_worker_count,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_left_out_paths::{
    lies_within_any,
    names_private_stage,
    nested_under,
    source_exclusions,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_stage_prefix::STAGE_PREFIX;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_snapshot::StagedSnapshot;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The name of the payload directory inside a stage container.
/// Why:
///   The payload mirrors the source's repository paths,
/// so the container can hold other private state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(stageContainer, 'payload')
/// ```
const PAYLOAD_NAME: &str = "payload";

/// What:
///  The unreadable entries of one stage as the text a person reads,
/// comma-separated.
/// Why:
///   The verbose log names every entry the copy left out,
/// so the person can look for those names in the new worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shown = (paths) => paths.map(shownRepositoryPath).join(', ')
/// ```
fn shown_unreadable(unreadable: &[Vec<u8>]) -> String {
    let mut names: Vec<String> = Vec::with_capacity(unreadable.len());
    for path in unreadable {
        names.push(shown_repository_path(path.as_slice()));
    }
    return names.join(", ");
}

/// What:
///  Names a fresh stage container beside a destination worktree,
/// creating nothing.
/// Why:
///   The copy records the name durably before it creates the container,
/// so an interrupted copy can be cleaned up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(dirname(destinationRoot), `${STAGE_PREFIX}${randomUUID()}`)
/// ```
pub fn new_stage_container(destination_root: &Path) -> Result<PathBuf, WorktreeCopyError> {
    let destination_parent: &Path = destination_root.parent().unwrap_or(destination_root);
    let unique: String = match random_uuid() {
        Ok(made) => made,
        Err(error) => return Err(raw_failure(&error.0)),
    };
    return Ok(destination_parent.join(format!("{STAGE_PREFIX}{unique}")));
}

/// What:
///  Stages every selected ignored entry of one source into a named stage container.
/// Why:
///   The stage is removed on any failure,
/// so a failed copy leaves nothing behind for a later invocation to replay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function stageIgnoredSnapshot({ sourceRoot, stageContainer, registeredRoots, gitPath }): Promise<StagedWorktreeSnapshot>;
/// ```
pub fn stage_ignored_snapshot(
    context: &GitContext,
    source_root: &Path,
    stage_container: &Path,
    registered_roots: &[PathBuf],
    selection: &CopySelection,
) -> Result<StagedSnapshot, WorktreeCopyError> {
    return stage_ignored_snapshot_for(
        context,
        source_root,
        stage_container,
        registered_roots,
        selection,
        None,
        &CopyCeiling::unbounded(),
    );
}

/// What:
///  `stage_ignored_snapshot` for a copy bound to one registration,
/// which records that binding in the container before the first ignored entry is copied.
/// Why:
///   A command killed while it stages leaves a container holding part of the source's ignored state and no journal;
/// the binding inside it is the only proof that the container is that copy's own,
/// so a later command may remove it and make the copy again,
/// and nothing else at that name is ever removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function stageIgnoredSnapshotFor({ context, sourceRoot, stageContainer, registeredRoots, selection, binding }): Promise<StagedSnapshot>;
/// ```
pub fn stage_ignored_snapshot_for(
    context: &GitContext,
    source_root: &Path,
    stage_container: &Path,
    registered_roots: &[PathBuf],
    selection: &CopySelection,
    binding: Option<&crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::Binding>,
    ceiling: &CopyCeiling,
) -> Result<StagedSnapshot, WorktreeCopyError> {
    let selecting: std::time::Instant = std::time::Instant::now();
    let nested: Vec<PathBuf> = nested_under(source_root, registered_roots);
    let git_selected: Vec<Vec<u8>> =
        select_roots(context, source_root, nested.as_slice(), selection)?;
    debug(
        "worktreeCopyStage",
        format!(
            "selected {} ignored roots in {} ms",
            git_selected.len(),
            selecting.elapsed().as_millis()
        )
        .as_str(),
    );
    create_private_directory(stage_container).map_err(raw_failure_of)?;
    // The registration goes in before the first byte of the payload, so a container killed at any later instruction says
    // which copy it belongs to.
    if let Some(bound) = binding
        && let Err(error) =
            crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_binding::record_stage_binding(
                stage_container,
                bound,
            )
    {
        std::fs::remove_dir_all(stage_container).map_err(raw_failure_of)?;
        return Err(error);
    }
    let stage_root: PathBuf = stage_container.join(PAYLOAD_NAME);
    create_private_tree(stage_root.as_path())?;
    let staged: Result<StagedSnapshot, WorktreeCopyError> = stage_into(
        source_root,
        registered_roots,
        stage_container,
        stage_root.as_path(),
        git_selected,
        selection.prune(),
        try_clone,
        ceiling,
    );
    // Any failure removes the whole container, so no partial stage survives the attempt.
    match staged {
        Ok(snapshot) => return Ok(snapshot),
        Err(error) => {
            // A failed removal replaces the copy failure, as the incumbent's cleanup throws its own error there.
            std::fs::remove_dir_all(stage_container).map_err(raw_failure_of)?;
            return Err(words_for_source(error, source_root));
        }
    }
}

/// What:
///  Words a raw failure of the staging steps with the source it was copying.
/// Why:
///   The user learns which worktree's ignored state could not be staged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new WorktreeCopyError(`monochromatic-git-policy-cli: could not stage ignored state from ${JSON.stringify(sourceRoot)}.`, error)
/// ```
fn words_for_source(
    error: WorktreeCopyError,
    source_root: &Path,
) -> WorktreeCopyError {
    let message: String = format!(
        "monochromatic-git-policy-cli: could not stage ignored state from {}.",
        quote(source_root.to_string_lossy().as_ref())
    );
    return wrap_raw(error, message.as_str());
}

/// What:
///  The roots Git listed that a copy walks:
///  without another command's stage,
///  without what the leave-out rule skips,
///  and without a nested worktree.
///  `Vec<Vec<u8>>` is a list of repository paths as raw bytes
///  (the sibling `Vec<String>` would need paths that are UTF-8).
/// Why:
///   The copy and the count said before a plain add must walk the same roots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const roots = gitSelected.filter((path) => !isStage(path) && !prune.skips(path) && !within(path, excluded));
/// ```
fn the_roots_a_copy_walks(
    source_root: &Path,
    git_selected: Vec<Vec<u8>>,
    excluded_source_roots: &[PathBuf],
    prune: Prune,
) -> Vec<Vec<u8>> {
    let mut candidate_roots: Vec<Vec<u8>> = Vec::new();
    for repository_path in git_selected {
        if names_private_stage(repository_path.as_slice())
            || prune.skips_path(repository_path.as_slice())
        {
            continue;
        }
        let Ok(source_path) = filesystem_path(source_root, repository_path.as_slice()) else {
            continue;
        };
        if lies_within_any(source_path.as_path(), excluded_source_roots) {
            continue;
        }
        candidate_roots.push(repository_path);
    }
    return candidate_roots;
}

/// What:
///  How much a copy of one source's ignored state would take:
///  the count of files and links,
///  and the sum of their lengths.
///  `u64` is an unsigned 64-bit whole number
///  (the sibling `usize` is 32 bits on some machines,
///  and `u32` ends at four billion bytes).
/// Why:
///   A person hears how much will be copied before the copying starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CopyAmount = { files: number; bytes: number };
/// ```
pub(crate) struct CopyAmount {
    /// The files and links the copy carries.
    pub(crate) files: u64,
    /// The sum of their lengths as the source reports them.
    pub(crate) bytes: u64,
}

/// What:
///  Walk the source's ignored state with the copy's own selection and leave-out rule,
///  and add up what it holds,
///  writing nothing.
///  `Result<CopyAmount, WorktreeCopyError>` is the answer or an error.
/// Why:
///   A plain add says what it will copy before Git runs,
///  and a second choice of files made only for that sentence would let the two differ.
///
/// # Errors
/// Git cannot list the ignored files,
/// or the walk cannot read the source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function amountACopyWouldTake(context, sourceRoot, registeredRoots, selection): CopyAmount;
/// ```
pub(crate) fn amount_a_copy_would_take(
    context: &GitContext,
    source_root: &Path,
    registered_roots: &[PathBuf],
    selection: &CopySelection,
) -> Result<CopyAmount, WorktreeCopyError> {
    let nested: Vec<PathBuf> = nested_under(source_root, registered_roots);
    // What: `?` hands the error to the caller and otherwise takes the value out.
    // Why: without Git's list there is nothing to count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitSelected = selectRoots(context, sourceRoot, nested, selection); // throws
    // ```
    let git_selected: Vec<Vec<u8>> =
        select_roots(context, source_root, nested.as_slice(), selection)?;
    // There is no stage yet, so the source itself stands in: its own name excludes nothing below it.
    let excluded_source_roots: Vec<PathBuf> =
        source_exclusions(source_root, registered_roots, source_root);
    let prune: Prune = selection.prune();
    let candidate_roots: Vec<Vec<u8>> = the_roots_a_copy_walks(
        source_root,
        git_selected,
        excluded_source_roots.as_slice(),
        prune,
    );
    // What: `&mut left_out` lends an empty record the walk fills with what it could not carry.
    // Why: the copy says those lines itself, and this count only needs the entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = collectPrunedManifest(sourceRoot, roots, excluded, prune, leftOut, noCeiling);
    // ```
    let mut left_out: LeftOut = LeftOut::default();
    let entries: Vec<WorktreeCopyEntry> = collect_pruned_manifest(
        source_root,
        candidate_roots.as_slice(),
        excluded_source_roots.as_slice(),
        prune,
        &mut left_out,
        &CopyCeiling::unbounded(),
    )?;
    let mut amount: CopyAmount = CopyAmount {
        files: 0,
        bytes: 0,
    };
    for entry in &entries {
        let Ok(path) = filesystem_path(source_root, entry.relative_path.as_slice()) else {
            continue;
        };
        // What: `symlink_metadata` reads what stands at the path without following a link.
        // Why: a link is copied as a link, so the length of what it names is not written.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = lstatSync(path);
        // ```
        let Ok(found) = std::fs::symlink_metadata(path) else {
            continue;
        };
        if found.is_dir() {
            continue;
        }
        amount.files = amount.files.saturating_add(1);
        amount.bytes = amount.bytes.saturating_add(found.len());
    }
    return Ok(amount);
}

/// What:
///  The copy steps that run once the private stage exists.
/// Why:
///   Separating them lets one cleanup cover every failure after the container is created.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { entries = await collectEntryManifest(...); await copyManifestEntries(...); await applyEntryModes(...); await assertFinalSourceEquivalence(...); } catch { await rm(stageContainer, ...); }
/// ```
fn stage_into(
    source_root: &Path,
    registered_roots: &[PathBuf],
    stage_container: &Path,
    stage_root: &Path,
    git_selected: Vec<Vec<u8>>,
    prune: Prune,
    clone: fn(&std::fs::File, &std::fs::File) -> bool,
    ceiling: &CopyCeiling,
) -> Result<StagedSnapshot, WorktreeCopyError> {
    let excluded_source_roots: Vec<PathBuf> =
        source_exclusions(source_root, registered_roots, stage_container);
    let candidate_roots: Vec<Vec<u8>> = the_roots_a_copy_walks(
        source_root,
        git_selected,
        excluded_source_roots.as_slice(),
        prune,
    );
    let started: std::time::Instant = std::time::Instant::now();
    let mut left_out: LeftOut = LeftOut::default();
    let entries: Vec<WorktreeCopyEntry> = collect_pruned_manifest(
        source_root,
        candidate_roots.as_slice(),
        excluded_source_roots.as_slice(),
        prune,
        &mut left_out,
        ceiling,
    )?;
    // A root the walk left out whole (another checkout, an unreadable directory) has no entry and is no root of the stage.
    let mut staged_paths: std::collections::HashSet<&[u8]> = std::collections::HashSet::new();
    for entry in &entries {
        staged_paths.insert(entry.relative_path.as_slice());
    }
    let mut selected_roots: Vec<Vec<u8>> = Vec::new();
    for repository_path in candidate_roots {
        if staged_paths.contains(repository_path.as_slice()) {
            selected_roots.push(repository_path);
        }
    }
    drop(staged_paths);
    if !left_out.unreadable.is_empty() {
        // The person gets the count and the first paths in one notice line; the verbose log keeps the whole list.
        debug(
            "worktreeCopyStage",
            format!(
                "{} unreadable ignored entries are left out of the copy from {}: {}",
                left_out.unreadable.len(),
                source_root.display(),
                shown_unreadable(left_out.unreadable.as_slice())
            )
            .as_str(),
        );
    }
    if !left_out.uncopiable.is_empty() {
        // The same one notice line for the entries a worktree cannot hold, so a dev server's socket never fails an add.
        debug(
            "worktreeCopyStage",
            format!(
                "{} ignored entries that cannot be copied into a worktree are left out of the copy from {}: {}",
                left_out.uncopiable.len(),
                source_root.display(),
                shown_unreadable(left_out.uncopiable.as_slice())
            )
            .as_str(),
        );
    }
    if !left_out.other_file_system.is_empty() {
        // An entry on another file system is said once, so the person knows the new worktree has no mount point of its own.
        debug(
            "worktreeCopyStage",
            format!(
                "{} ignored entries on another file system are left out of the copy from {}: {}",
                left_out.other_file_system.len(),
                source_root.display(),
                shown_unreadable(left_out.other_file_system.as_slice())
            )
            .as_str(),
        );
    }
    if !left_out.mount_table_unreadable.is_empty() {
        // An entry the walk could not place is said once, and said as one it could not tell about rather than as foreign.
        debug(
            "worktreeCopyStage",
            format!(
                "{} ignored entries are left out of the copy from {} because the mount table could not be read: {}",
                left_out.mount_table_unreadable.len(),
                source_root.display(),
                shown_unreadable(left_out.mount_table_unreadable.as_slice())
            )
            .as_str(),
        );
    }
    let walked: std::time::Duration = started.elapsed();
    let copied_manifest: CopiedManifest =
        copy_manifest_entries_with(source_root, stage_root, entries.as_slice(), clone, ceiling)?;
    let copied: std::time::Duration = started.elapsed();
    // The copy settles the stage against the source: what went away is dropped, what changed is copied again,
    //  and what will not hold still stays in its source and is named rather than failing an add Git already made.
    let settled: Settled = settle_the_copy(SettlingRequest {
        source_root,
        stage_root,
        selected_roots: selected_roots.as_slice(),
        excluded_source_roots: excluded_source_roots.as_slice(),
        prune,
        entries,
        stamps: copied_manifest.stamps,
        clone,
        gone: copied_manifest.gone,
    })?;
    let staged_entries: Vec<WorktreeCopyEntry> = settled.entries;
    let stamps: Vec<Option<FileStamp>> = settled.stamps;
    // The names the copy found in another kind are the entries no worktree can hold, like the ones the walk left out,
    // so one notice counts and names them all.
    let mut uncopiable: Vec<Vec<u8>> = left_out.uncopiable;
    uncopiable.extend(settled.uncopiable);
    debug(
        "worktreeCopyStage",
        format!(
            "staged {} entries ({} cloned under a stamp) in {} ms: walk {} ms, copy by {} workers {} ms, settling and modes {} ms; {} went away and {} kept changing",
            staged_entries.len(),
            stamps.iter().flatten().count(),
            started.elapsed().as_millis(),
            walked.as_millis(),
            copy_worker_count(staged_entries.len()),
            (copied - walked).as_millis(),
            (started.elapsed() - copied).as_millis(),
            settled.gone,
            settled.unsettled.len()
        )
        .as_str(),
    );
    return Ok(StagedSnapshot {
        entries: staged_entries,
        selected_roots,
        source_root: source_root.to_path_buf(),
        stage_container: stage_container.to_path_buf(),
        stage_root: stage_root.to_path_buf(),
        unreadable: left_out.unreadable,
        uncopiable,
        unsettled: settled.unsettled,
        other_file_system: left_out.other_file_system,
        mount_table_unreadable: left_out.mount_table_unreadable,
    });
}

/// Stage controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_stage_tests.rs"]
mod tests;
