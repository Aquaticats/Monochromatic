//! What:
//!  The temporary private index and scratch tree that rewrite a merge's tree with
//!  raised package manifests.
//! Why:
//!  The isolated merge path bypasses the commit policy pass,
//!  so a merge on `main` applies the changed-package and dependent plans to its tree
//!  through the same correction staging the commit path uses,
//!  without touching the real index or the checkout.
//!  The scratch tree is removed when the rewrite ends, whether it raised a version or not.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const rewrite = await TreeRewrite.begin({ session, commonDir, gitDir });
//! ```

/// What:
///  The planner's manifest bump and tracked modes.
/// Why:
///  Each bump is written as one whole-content correction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ManifestBump } from 'monochromatic_dependent_version_bump_check/planning_version_bumps_of_dependents/dependent_version_plan';
/// ```
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_plan::ManifestBump;
/// The planner's tracked mode.
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_content::TrackedMode;
/// What:
///  The candidate modes and correction type.
/// Why:
///  The private index takes Git's modes and whole-file corrections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CandidateMode } from '../reading_what_a_commit_would_save/reading_the_bytes_a_commit_would_save/object_names_and_modes';
/// ```
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
/// The whole-content correction a policy proposes.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::Correction;
/// What:
///  The private-index writer shared with the commit path.
/// Why:
///  The correction staging writes blobs and entries without touching the real index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PrivateStage, stage_corrections } from '../the_commit_command/preparing_a_commit_and_running_the_git_it_needs/private_index_stage';
/// ```
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::private_index_stage::{
    PrivateStage,
    stage_corrections,
};
/// What:
///  The scratch tree preparation and cleanup.
/// Why:
///  The temporary index lives under the repository's scratch folder and is removed after use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { prepare_commit_scratch } from '../waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/private_scratch_places';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places::prepare_commit_scratch;
/// The scratch cleanup bound and removal.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_entry_removal::{
    SCRATCH_REMOVAL_CEILING,
    remove_within,
};
/// What:
///  The program's names for repository scratch.
/// Why:
///  The scratch tree is named with the program's commit-tree prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SCRATCH_PLACES } from '../waits_logs_names_and_checksums_used_everywhere/every_name_this_program_answers_to_and_keeps_on_disk/wrapper_names_old_and_new';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SCRATCH_PLACES;
/// Random names for the scratch tree.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// The merge session and its Git context.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The request and reply types of one Git run.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
/// The repository selection that names an external Git directory and work tree.
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::repository_selection::of_paths;
/// The shared Git runner.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// Borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};
/// Shared byte handles.
use std::rc::Rc;

/// What:
///  The scratch tree and private index of one merge tree rewrite.
/// Why:
///  The tree stages blobs and entries into the scratch index,
///  and its drop removes the scratch tree after the rewrite ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TreeRewrite = { context: GitContext; root: PathBuf; index: PathBuf; scratch: PathBuf };
/// ```
pub(crate) struct TreeRewrite {
    /// The Git context rooted at the worktree top.
    context: GitContext,
    /// The worktree top the private-index Git commands run in.
    root: PathBuf,
    /// The private index inside the scratch tree.
    index: PathBuf,
    /// The scratch tree the drop removes.
    scratch: PathBuf,
}

/// What:
///  Create the scratch tree and private index of one rewrite.
/// Why:
///  The merge names its own unique scratch tree,
///  and the private index lives there until the rewrite ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// static begin(session, root, commonDir, gitDir): TreeRewrite;
/// ```
impl TreeRewrite {
    pub(crate) fn begin(
        session: &Session,
        root: &Path,
        common_dir: &Path,
        git_dir: &Path,
    ) -> Result<Self, String> {
        let unique: String = random_uuid().unwrap_or_default();
        let scratch_name: String = format!(
            "{}-version-rise-{unique}",
            SCRATCH_PLACES.commit_tree_prefix
        );
        let scratch: PathBuf = match prepare_commit_scratch(
            common_dir,
            git_dir,
            scratch_name.as_str(),
            SCRATCH_REMOVAL_CEILING,
            SCRATCH_PLACES,
        ) {
            Ok(found) => found,
            Err(error) => return Err(format!("preparing a merge scratch tree failed: {error}")),
        };
        let index: PathBuf = scratch.join("version-rise.index");
        let context: GitContext = GitContext {
            real_git: session.context.real_git.clone(),
            overlay: session.context.overlay.clone(),
            global_prefix: of_paths(git_dir, root),
            common_dir: Some(common_dir.to_path_buf()),
            step_record: session.context.step_record.clone(),
        };
        return Ok(Self {
            context,
            root: root.to_path_buf(),
            index,
            scratch,
        });
    }

    /// What:
    ///  Load the merge tree into the private index.
    /// Why:
    ///  Later writes update only the manifests a plan raised.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// start(tree: string): void;
    /// ```
    pub(crate) fn start(
        &self,
        tree: &str,
    ) -> Result<(), String> {
        let _ = private_git(
            &self.context,
            self.root.as_path(),
            self.index.as_path(),
            &["read-tree", tree],
            None,
        )?;
        return Ok(());
    }

    /// What:
    ///  Apply one stage's corrections to the private index and answer its tree.
    /// Why:
    ///  The merge tree is replaced only in the manifests a plan raised.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writeTreeWith(bumps: ManifestBump[]): string;
    /// ```
    pub(crate) fn write_tree_with(
        &self,
        bumps: &[ManifestBump],
    ) -> Result<String, String> {
        let mut corrections: Vec<Correction> = Vec::new();
        for bump in bumps {
            if let Some(correction) = correction_of(bump) {
                corrections.push(correction);
            }
        }
        if !corrections.is_empty() {
            let stage: PrivateStage<'_> = PrivateStage {
                context: &self.context,
                cwd: self.root.as_path(),
                index: self.index.as_path(),
                object_directory: None,
            };
            if let Err(message) = stage_corrections(&stage, corrections.as_slice()) {
                return Err(message);
            }
        }
        let output: Vec<u8> = private_git(
            &self.context,
            self.root.as_path(),
            self.index.as_path(),
            &["write-tree"],
            None,
        )?;
        let tree: String = String::from_utf8_lossy(output.as_slice()).trim().to_owned();
        if tree.is_empty() {
            return Err(String::from("git write-tree printed no tree"));
        }
        return Ok(tree);
    }
}

/// What:
///  Whether a merge touched any path under `package/`.
/// Why:
///  A merge outside every package cannot raise a registry version,
///  so the version-rise stage returns at once on a commit that changes none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const touchesPackage = (paths) => paths.some((path) => path.startsWith('package/'));
/// ```
pub(crate) fn touches_package(paths: &[Vec<u8>]) -> bool {
    for path in paths {
        if path.starts_with(b"package/") {
            return true;
        }
    }
    return false;
}

/// What:
///  Remove the scratch tree when the rewrite ends.
/// Why:
///  A failed or finished merge leaves no temporary index behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// finalize() { removeWithin(scratch); }
/// ```
impl Drop for TreeRewrite {
    fn drop(&mut self) {
        let _ = remove_within(self.scratch.as_path(), SCRATCH_REMOVAL_CEILING);
    }
}

/// What:
///  The correction a manifest bump writes into the merge tree.
/// Why:
///  The merge tree is rewritten through the private index with whole manifest bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const correctionOf = (bump) => ({ path: bump.path, mode: bump.mode, before: bump.original, after: bump.replacement });
/// ```
fn correction_of(bump: &ManifestBump) -> Option<Correction> {
    let mode: CandidateMode = match bump.mode {
        TrackedMode::Regular => CandidateMode::Regular,
        TrackedMode::Executable => CandidateMode::Executable,
        TrackedMode::Symlink | TrackedMode::Submodule => return None,
    };
    return Some(Correction {
        path: bump.path.clone(),
        mode,
        before: Rc::from(bump.original.as_slice()),
        after: Rc::from(bump.replacement.as_slice()),
    });
}

/// What:
///  Run one private-index Git command and return its stdout.
/// Why:
///  The temporary index is read and written with Git's own plumbing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function privateGit(context, root, index, args, input): Promise<Buffer>;
/// ```
fn private_git(
    context: &GitContext,
    root: &Path,
    index: &Path,
    arguments: &[&str],
    input: Option<Vec<u8>>,
) -> Result<Vec<u8>, String> {
    let mut request: GitRequest = GitRequest::new(root, arguments);
    request.index = Some(index.to_path_buf());
    request.input = input;
    let output = match run_git(context, &request) {
        Ok(found) => found,
        Err(error) => return Err(format!("starting git {}: {error}", arguments.join(" "))),
    };
    if !output.succeeded() {
        return Err(format!(
            "git {} failed: {}",
            arguments.join(" "),
            output.error_text()
        ));
    }
    return Ok(output.stdout);
}
