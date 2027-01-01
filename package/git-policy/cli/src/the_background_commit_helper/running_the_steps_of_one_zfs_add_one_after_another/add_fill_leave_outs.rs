//! What:
//!  The fill's leave-outs:
//!  the trash the clone's own content is set aside in,
//!  the record of what it holds,
//!  and the trash a resumed add finds.
//! Why:
//!  The clone carries files the caller's checkout holds and the new worktree must not,
//!  and each one goes into the trash rather than being removed,
//!  so a kill
//!  after the leave-out leaves a record of what was set aside
//!  (`doc/planning/cli-git-zfs-dirty-main-restore-on-rung-1-design.md`,
//!  "The restore",
//!  step 5).
//!  A resumed add finds the trash its own earlier run made and reuses it instead of leaving a second one,
//!  `add_fill.rs` runs the fill in order and would go over the file-size limit carrying these,
//!  and the trash's own words are the wrapper's trash module's,
//!  so this file is the leave-out and its record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const manifest = leaveOutTheClone(input); // the snapshot's own trash
//! const found = theExistingTrash(cloneRoot); // one trash, or none
//! ```

use super::add_proof_origin_records::publish_left_out_changes;
use super::add_proof_tree::record_fill_change;
use super::add_route_report::end_step_with;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_chromapm_question::package_leave_outs_from_index;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_fill_input_and_result::FillInput;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin_step;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_snapshot_placeholders::remove_snapshot_placeholders;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::Capture;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_frozen_proof::prove_the_clone;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_snapshot_placeholders_hand_over::HandOver;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_leaves_out::PackageLeaveOuts;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_dirty_restore_stage_git_questions::{
    StageQuestions,
    stage_questions,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_proof_when_a_clone_was_made::read_when_now;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash::prune_snapshot_beside_destination_with_candidates;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_ladder_target::Target;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash_shared::{
    Pruned,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::{
    TrashManifest,
    is_trash_name,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_own_manifest;
use std::os::unix::ffi::OsStrExt;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;

/// The clone proof's inputs as one job beside the chromapm question.
pub(super) struct ProofBeside<'a> {
    pub(super) capture: &'a Capture,
    pub(super) clone_root: &'a Path,
}

/// Run the clone proof beside the chromapm question,
/// which only reads the same clone.
pub(super) fn prove_clone_beside(job: ProofBeside<'_>) -> Result<(), String> {
    return prove_the_clone(job.capture, job.clone_root);
}

/// What:
///  Ask the clone's own status and untracked listing
///  before anything in it moves,
///  so the leave-out walk starts at the paths this clone holds now.
/// Why:
///  The source's status was taken before the snapshot;
///  a folder made between it and the snapshot is in the clone and not in that answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const questions = stageQuestions({ context, target: { admin, index: join(clone, '.git/index'), commit }, stage: clone });
/// ```
pub(super) fn clone_questions(input: &FillInput<'_>) -> Result<StageQuestions, String> {
    let target: Target = Target {
        admin: input.admin_path.to_path_buf(),
        index: Some(input.clone_root.join(".git/index")),
        pointer: input.pointer.to_vec(),
        commit: input.capture.head.clone(),
        differs: false,
        line: String::new(),
    };
    let asked_at = read_when_now();
    let mut questions: StageQuestions = stage_questions(input.context, &target, input.clone_root)?;
    questions.asked_at = asked_at;
    return Ok(questions);
}

/// The clone's untracked and ignored folders,
/// which the leave-out walk begins at.
pub(crate) fn candidate_folders_of(
    questions: &StageQuestions,
    clone_root: &Path,
) -> Vec<Vec<u8>> {
    let mut folders: Vec<Vec<u8>> = Vec::new();
    for path in &questions.ignored {
        if let Some(folder) = path.strip_suffix(b"/")
            && !folder.is_empty()
        {
            folders.push(folder.to_vec());
        }
    }
    for path in &questions.untracked {
        let full: PathBuf = clone_root.join(std::ffi::OsStr::from_bytes(path));
        if !path.is_empty()
            && std::fs::symlink_metadata(full).is_ok_and(|facts| return facts.is_dir())
        {
            folders.push(path.clone());
        }
    }
    folders.sort();
    folders.dedup();
    return folders;
}

/// The trash the leave-out makes for the clone,
/// written so a kill after it leaves a record of what it set aside,
/// reusing the clone's questions when they were asked before it.
pub(super) fn leave_out_the_clone(
    input: &FillInput<'_>,
    package_leave_outs: Arc<PackageLeaveOuts>,
    questions: Option<&StageQuestions>,
) -> Result<Option<TrashManifest>, String> {
    let candidates: Option<Vec<Vec<u8>>> =
        questions.map(|found| return candidate_folders_of(found, input.clone_root));
    let pruned: Pruned = prune_snapshot_beside_destination_with_candidates(
        input.clone_root,
        input.source,
        input.plan.destination.as_path(),
        Some(package_leave_outs),
        candidates.as_deref(),
    )?;
    let mut hand_over: HandOver = HandOver::starting(pruned.trash);
    let root: std::fs::File = match open_root(input.clone_root) {
        Ok(root) => root,
        Err(error) => {
            return Err(format!(
                "the clone root {} cannot be opened without a link ({error})",
                input.clone_root.display()
            ));
        }
    };
    remove_snapshot_placeholders(&root, input.source, input.plan, &mut hand_over)?;
    let finished: Option<TrashManifest> = hand_over.finish();
    let manifest: Option<TrashManifest> = a_clones_trash(finished);
    if let Some(written) = manifest.as_ref() {
        worktree_trash_own_manifest::write(input.clone_root, written)?;
    }
    return Ok(manifest);
}

/// What:
///  Ask the clone's questions and chromapm what package and build state the clone leaves out,
///  set the clone's leave-outs aside,
///  and write the record of what the fill changed;
///  answer the trash and the questions the restore reuses.
/// Why:
///  This is the fill's leave-out part after the proof or the package question ran beside it;
///  the ask is its own step when no proof ran beside it.
pub(super) fn fill_the_leave_outs(
    input: &FillInput<'_>,
    leave_outs_beside_proof: Option<Arc<PackageLeaveOuts>>,
    fresh_proof: bool,
    original_git: Option<&str>,
) -> Result<(Option<TrashManifest>, Option<StageQuestions>), String> {
    let package_leave_outs: Arc<PackageLeaveOuts> = match leave_outs_beside_proof {
        Some(found) => found,
        None => end_step_with(
            begin_step("zfsPackageLeaveOuts"),
            package_leave_outs_from_index(
                input.clone_root,
                input.source.clean.index_bytes.as_slice(),
                input.source.clean.hash_length,
            ),
        ),
    };
    let leave_out_step = begin_step("zfsLeaveOuts");
    let mut questions_before: Option<StageQuestions> = None;
    if input.clone_root.join(".git/index").is_file() {
        match clone_questions(input) {
            Ok(found) => questions_before = Some(found),
            Err(error) => {
                debug(
                    "addFill",
                    format!("the clone's questions were not asked before the leave-out ({error})")
                        .as_str(),
                );
            }
        }
    }
    let left_out: Option<TrashManifest> = end_step_with(
        leave_out_step,
        leave_out_the_clone(input, package_leave_outs, questions_before.as_ref()),
    )?;
    if fresh_proof {
        end_step_with(
            begin_step("zfsFillRecords"),
            publish_left_out_changes(
                input.home,
                input.slot,
                input.nonce,
                input.clone_root,
                left_out.as_ref(),
            ),
        )?;
    } else if let Some(administration) = original_git {
        end_step_with(
            begin_step("zfsFillTreeDigest"),
            record_fill_change(
                input.home,
                input.slot,
                input.nonce,
                input.clone_root,
                administration,
            ),
        )?;
    }
    input.stops.hold("leave-outs")?;
    input.stops.after("leave-outs");
    return Ok((left_out, questions_before));
}

/// What:
///  Mark a clone's leave-out trash as kept until its worktree is removed.
/// Why:
///  A ZFS clone's trash shares its blocks with the source snapshot,
///  so removing its set-aside directories or its copied Git administration frees nothing;
///  the whole trash stays until the worktree goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = markKept(manifest); // manifest && { ...manifest, kept: true }
/// ```
pub(super) fn a_clones_trash(manifest: Option<TrashManifest>) -> Option<TrashManifest> {
    let mut kept = manifest?;
    kept.kept = true;
    return Some(kept);
}

/// The trash an earlier run of this add left,
/// when one stands.
pub(super) fn the_existing_trash(clone_root: &Path) -> Result<Option<TrashManifest>, String> {
    let parent: PathBuf = clone_root.join(TRASH_PARENT);
    let listing: std::fs::ReadDir = match std::fs::read_dir(parent.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "the trash place {} cannot be listed ({error})",
                parent.display()
            ));
        }
    };
    let mut found: Vec<TrashManifest> = Vec::new();
    for listed in listing {
        let entry: std::fs::DirEntry = match listed {
            Ok(entry) => entry,
            Err(error) => {
                return Err(format!(
                    "the trash place {} cannot be listed ({error})",
                    parent.display()
                ));
            }
        };
        let Some(name) = entry.file_name().to_str().map(String::from) else {
            continue;
        };
        if !is_trash_name(name.as_str()) {
            continue;
        }
        let is_directory: bool = match entry.file_type() {
            Ok(kind) => kind.is_dir(),
            Err(_unreadable) => continue,
        };
        if !is_directory {
            continue;
        }
        // A folder a cut left before its manifest has no record and proves nothing, so it blocks nothing.
        if let Some(manifest) = worktree_trash_own_manifest::read(clone_root, name.as_str()) {
            found.push(manifest);
        }
    }
    let mut chosen: Option<TrashManifest> = None;
    for manifest in found {
        let better: bool = match &chosen {
            None => true,
            Some(current) => {
                let copied_more: bool =
                    manifest.copied_git.is_some() && current.copied_git.is_none();
                let copied_same: bool =
                    manifest.copied_git.is_some() == current.copied_git.is_some();
                copied_more
                    || (copied_same
                        && (manifest.entries.len() > current.entries.len()
                            || (manifest.entries.len() == current.entries.len()
                                && manifest.name.as_str() < current.name.as_str())))
            }
        };
        if better {
            chosen = Some(manifest);
        }
    }
    return Ok(chosen);
}

/// The trash a filled clone holds,
/// for the resume that finds the exchange already done.
pub fn the_trash_of_a_filled_clone(clone_root: &Path) -> Result<Option<TrashManifest>, String> {
    return the_existing_trash(clone_root);
}
