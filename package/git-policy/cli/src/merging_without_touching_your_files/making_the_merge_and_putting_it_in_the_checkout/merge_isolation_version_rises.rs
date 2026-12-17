//! What:
//!  Raise the versions of registry packages whose shipped content changed in a merge
//!  landing on `main`, then raise their dependents.
//! Why:
//!  A merge lands on `main` like an ordinary commit,
//!  and the isolated merge path bypasses the commit policy pass,
//!  so this step rewrites the merge tree before the merge commit is made.
//!  It compares the merge tree against the first parent,
//!  applies the same pure plans the commit policies use,
//!  and writes only the changed package manifests into the tree.
//!  A branch other than `main` and a disabled policy leave the tree untouched.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const tree = await raiseChangedVersionsOnMerge({ session, head, tree, commonDir, gitDir, root });
//! ```

/// What:
///  The plan for changed package versions.
/// Why:
///  The merge uses the same planner as the commit policy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangedPackagePlanOutcome, plan_changed_package_bumps } from 'monochromatic_dependent_version_bump_check/planning_version_bumps_of_dependents/dependent_version_changed_packages';
/// ```
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_changed_packages::{
    ChangedPackagePlanOutcome,
    plan_changed_package_bumps,
};
/// What:
///  The existing dependent plan run after the direct rises.
/// Why:
///  Every raised package's dependents rise in the same merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlanOutcome, plan_workspace_bumps } from 'monochromatic_dependent_version_bump_check/planning_version_bumps_of_dependents/dependent_version_plan';
/// ```
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_plan::{
    ManifestBump,
    PlanOutcome,
    plan_workspace_bumps,
};
/// What:
///  The content seam and its failure types.
/// Why:
///  Both plans read the merge tree and first-parent tree through the store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ContentUnavailable, PlanError, TrackedMode, TrackedPath, WorkspaceContent } from 'monochromatic_dependent_version_bump_check/planning_version_bumps_of_dependents/dependent_version_content';
/// ```
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_content::{
    ContentUnavailable,
    TrackedMode,
    TrackedPath,
    WorkspaceContent,
};
/// What:
///  The messages for plan failures.
/// Why:
///  A refused merge names the policy and the file it could not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plan_error_message_for } from 'monochromatic_dependent_version_bump_check/planning_version_bumps_of_dependents/dependent_version_content';
/// ```
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_content::plan_error_message_for;
/// What:
///  The message for a version that cannot be raised automatically.
/// Why:
///  The merge stops before writing and tells the person to bump that package by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { unsupported_message } from 'monochromatic_dependent_version_bump_check/planning_version_bumps_of_dependents/dependent_version_release';
/// ```
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_release::unsupported_message;
/// What:
///  The policy name used in diagnostics.
/// Why:
///  Messages name the check that refused the merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHANGED_PACKAGE_VERSION_POLICY_NAME } from '../checking_version_bumps_in_a_commit';
/// ```
use crate::running_every_check_in_order::checking_version_bumps_in_a_commit::policy_changed_package_version::CHANGED_PACKAGE_VERSION_POLICY_NAME;
/// What:
///  The candidate store, records and versions.
/// Why:
///  The merge tree and first-parent tree are read through one store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CandidateStore } from '../reading_what_a_commit_would_save/reading_the_bytes_a_commit_would_save/owner_of_candidate_versions';
/// ```
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::owner_of_candidate_versions::CandidateStore;
/// What:
///  The object name parser and candidate modes.
/// Why:
///  The tree and commit names arrive as text;
///  the store reads object names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CandidateMode, ObjectId, parse_object_id } from '../reading_what_a_commit_would_save/reading_the_bytes_a_commit_would_save/object_names_and_modes';
/// ```
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::{
    CandidateMode,
    ObjectId,
    parse_object_id,
};
/// What:
///  Candidate records and their changes.
/// Why:
///  A tree listing is turned into a version of all of its files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CandidateChange, CandidateRecord } from '../reading_what_a_commit_would_save/reading_the_bytes_a_commit_would_save/reading_diff_records';
/// ```
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_diff_records::{
    CandidateChange,
    CandidateRecord,
};
/// What:
///  The immutable candidate version.
/// Why:
///  The seam answers candidate and base bytes from the two versions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Candidate, CandidateVersion } from '../reading_what_a_commit_would_save/reading_the_bytes_a_commit_would_save/one_candidate_version';
/// ```
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_candidate_version::CandidateVersion;
/// What:
///  The corrections a private index receives.
/// Why:
///  Each manifest bump is one whole-content correction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Correction } from '../running_every_check_in_order/running_the_policies_at_one_point_and_deciding_the_outcome/content_offered_to_policies';
/// ```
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
/// What:
///  The scratch cleanup bound and removal.
/// Why:
///  A failed or finished merge removes its own temporary index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SCRATCH_REMOVAL_CEILING, remove_within } from '../waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/scratch_entry_removal';
/// ```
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
/// What:
///  Random names.
/// Why:
///  A merge's scratch tree has a name no other command makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { random_uuid } from '../waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/random_names';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// What:
///  The configuration loader and policy types.
/// Why:
///  The policy is off unless the repository lists it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { load_repository_config } from '../your_settings_for_this_wrapper/the_settings_file_cli_git_config_jsonc/finding_and_reading_the_settings_file';
/// ```
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::load_repository_config;
/// What:
///  The typed policy identity and severity.
/// Why:
///  The merge reads whether the new policy runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PolicyId, Severity } from '../understanding_the_git_command_you_typed/the_control_words_policy_names_and_process_start_directory/names_of_the_built_in_policies';
/// ```
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::{
    PolicyId,
    Severity,
};
/// What:
///  The merge session and its Git context.
/// Why:
///  Git reads and writes use the invocation's prefix and overlay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Session } from '../merging_without_touching_your_files/keeping_every_byte_of_the_persons_own_work_while_the_merge_lands/merge_isolation_git_reads';
/// ```
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// What:
///  Real Git types.
/// Why:
///  The reads and writes use the shared Git runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GitRequest } from '../waits_logs_names_and_checksums_used_everywhere/the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run/transaction_git_request_and_reply_types';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest;
/// What:
///  The shared Git runner.
/// Why:
///  The private index starts from the merge tree and yields the rewritten tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { run_git } from '../running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/transaction_git';
/// ```
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// Borrowed paths and owned path buffers.
use std::path::{
    Path,
    PathBuf,
};
/// Shared candidate versions.
use std::rc::Rc;

/// What:
///  The merge tree and first-parent tree as the planner's content seam.
/// Why:
///  Both plans read manifests and shipped files through this one provider,
///  starting no Git process of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MergeWorkspace = { store: CandidateStore; candidate: CandidateVersion; base: CandidateVersion };
/// ```
struct MergeWorkspace<'a> {
    /// The store bound to the repository objects.
    store: &'a mut CandidateStore,
    /// Every file of the merge tree.
    candidate: Rc<CandidateVersion>,
    /// Every file of the first-parent commit.
    base: Rc<CandidateVersion>,
}

/// What:
///  A candidate-layer failure as a seam failure.
/// Why:
///  The planner reports a path and a reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seamFailure = (path, message) => ({ path, reason: message });
/// ```
fn seam_failure(
    path: Option<&[u8]>,
    message: &str,
) -> ContentUnavailable {
    return ContentUnavailable {
        path: path.map(<[u8]>::to_vec),
        reason: String::from(message),
    };
}

/// What:
///  The planner seam over the two tree versions.
/// Why:
///  The planner stays pure and reads the merge tree through the store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MergeWorkspace implements WorkspaceContent {}
/// ```
impl WorkspaceContent for MergeWorkspace<'_> {
    fn tracked_paths(&mut self) -> Result<Vec<TrackedPath>, ContentUnavailable> {
        let mut paths: Vec<TrackedPath> = Vec::new();
        for candidate in self.candidate.candidates() {
            paths.push(TrackedPath {
                path: candidate.path.clone(),
                mode: tracked_mode(candidate.mode),
            });
        }
        return Ok(paths);
    }

    fn base_tracked_paths(&mut self) -> Result<Vec<TrackedPath>, ContentUnavailable> {
        let mut paths: Vec<TrackedPath> = Vec::new();
        for candidate in self.base.candidates() {
            paths.push(TrackedPath {
                path: candidate.path.clone(),
                mode: tracked_mode(candidate.mode),
            });
        }
        return Ok(paths);
    }

    fn candidate_bytes(
        &mut self,
        path: &[u8],
    ) -> Result<Vec<u8>, ContentUnavailable> {
        let Some(candidate) = self.candidate.candidate_at_path(path) else {
            return Err(seam_failure(
                Some(path),
                "the merge tree does not track this path",
            ));
        };
        return match self.store.bytes(candidate) {
            Ok(bytes) => Ok(bytes.to_vec()),
            Err(error) => Err(seam_failure(Some(path), error.message.as_str())),
        };
    }

    fn base_bytes(
        &mut self,
        path: &[u8],
    ) -> Result<Option<Vec<u8>>, ContentUnavailable> {
        let Some(candidate) = self.base.candidate_at_path(path) else {
            return Ok(None);
        };
        return match self.store.bytes(candidate) {
            Ok(bytes) => Ok(Some(bytes.to_vec())),
            Err(error) => Err(seam_failure(Some(path), error.message.as_str())),
        };
    }
}

/// What:
///  The planner's mode for one candidate mode.
/// Why:
///  The two enumerations name the same four Git modes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trackedMode = (mode) => mode === 'gitlink' ? 'submodule' : mode;
/// ```
fn tracked_mode(mode: CandidateMode) -> TrackedMode {
    match mode {
        CandidateMode::Regular => return TrackedMode::Regular,
        CandidateMode::Executable => return TrackedMode::Executable,
        CandidateMode::Symlink => return TrackedMode::Symlink,
        CandidateMode::Gitlink => return TrackedMode::Submodule,
    }
}

/// What:
///  Turn a tree listing into records a version keeps.
/// Why:
///  A tree listing marks every file added;
///  the version only needs path, mode and object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const versionRecords = (treeRecords) => treeRecords.map((entry) => ({ path: entry.path, mode: entry.mode, change: 'modified', object: entry.object }));
/// ```
fn version_records(
    entries: &[crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_tree_listings::TreeRecord]
) -> Vec<CandidateRecord> {
    let mut records: Vec<CandidateRecord> = Vec::with_capacity(entries.len());
    for entry in entries {
        records.push(CandidateRecord {
            path: entry.path.clone(),
            mode: entry.mode,
            change: CandidateChange::Modified,
            object: Some(entry.object.clone()),
        });
    }
    return records;
}

/// What:
///  The changed paths between two versions.
/// Why:
///  The planner judges only changed paths,
///  including deletions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changed_paths(candidate, base): Uint8Array[];
/// ```
fn changed_paths(
    candidate: &CandidateVersion,
    base: &CandidateVersion,
) -> Vec<Vec<u8>> {
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for entry in candidate.candidates() {
        let changed: bool = match base.candidate_at_path(entry.path.as_slice()) {
            None => true,
            Some(base_entry) => base_entry.mode != entry.mode || base_entry.object != entry.object,
        };
        if changed {
            paths.push(entry.path.clone());
        }
    }
    for entry in base.candidates() {
        if candidate.candidate_at_path(entry.path.as_slice()).is_none() {
            paths.push(entry.path.clone());
        }
    }
    return paths;
}

/// What:
///  Build the workspace for one tree against the first parent.
/// Why:
///  Each rewrite stage creates its own store and versions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workspaceFor({ session, tree, baseCommit }) { const store = CandidateStore.new(...); ... }
/// ```
fn workspace_for(
    store: &mut CandidateStore,
    tree: &ObjectId,
    base_commit: &ObjectId,
) -> Result<(Rc<CandidateVersion>, Rc<CandidateVersion>), String> {
    let candidate_records: Vec<CandidateRecord> = match store.tree_records(tree) {
        Ok(found) => found,
        Err(error) => return Err(error.message.clone()),
    };
    let candidate: Rc<CandidateVersion> = store.derived_version(candidate_records);
    let base_records: Vec<crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_tree_listings::TreeRecord> = match store.commit_tree_records(base_commit) {
        Ok(found) => found,
        Err(error) => return Err(error.message.clone()),
    };
    let base: Rc<CandidateVersion> =
        store.derived_version(version_records(base_records.as_slice()));
    return Ok((candidate, base));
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
/// async function privateGit(session, index, args, input): Promise<Buffer>;
/// ```
fn private_git(
    session: &Session,
    index: &Path,
    arguments: &[&str],
    input: Option<Vec<u8>>,
) -> Result<Vec<u8>, String> {
    let mut request: GitRequest = GitRequest::new(Path::new("."), arguments);
    request.index = Some(index.to_path_buf());
    request.input = input;
    let output = match run_git(&session.context, &request) {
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

/// What:
///  Apply one stage's corrections to the private index and answer its tree.
/// Why:
///  The merge's merge-tree tree is replaced only in the manifests a plan raised.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeTreeWith(session, index, bumps): Promise<string>;
/// ```
fn write_tree_with(
    session: &Session,
    index: &Path,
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
            context: &session.context,
            cwd: Path::new("."),
            index,
            object_directory: None,
        };
        if let Err(message) = stage_corrections(&stage, corrections.as_slice()) {
            return Err(message);
        }
    }
    let output: Vec<u8> = private_git(session, index, &["write-tree"], None)?;
    let tree: String = String::from_utf8_lossy(output.as_slice()).trim().to_owned();
    if tree.is_empty() {
        return Err(String::from("git write-tree printed no tree"));
    }
    return Ok(tree);
}

/// What:
///  Whether a changed path is under a workspace package directory.
/// Why:
///  A merge touching no package path raises no package version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const touchesPackage = (paths) => paths.some((path) => path.startsWith('package/'));
/// ```
fn touches_package(paths: &[Vec<u8>]) -> bool {
    for path in paths {
        if path.starts_with(b"package/") {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether the worktree's checked-out branch is `main`.
/// Why:
///  Versions rise only for commits landing on `main`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const onMain = (gitDir) => readFileSync(join(gitDir, 'HEAD'), 'utf8').trim() === 'ref: refs/heads/main';
/// ```
fn checkout_is_main(git_dir: &Path) -> bool {
    let head_file: PathBuf = git_dir.join("HEAD");
    let Ok(text) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at(
        head_file.as_path(),
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::SMALL_FILE_LIMIT,
    ) else {
        return false;
    };
    return text.trim() == "ref: refs/heads/main";
}

/// What:
///  Raise changed package versions and their dependents in a merge tree on `main`.
/// Why:
///  The merge commit is made from this tree;
///  a merge off `main`, a disabled policy and a merge with no package path change
///  return the original tree untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function raise_changed_versions_on_merge({ session, root, gitDir, commonDir, head, tree }): Promise<string>;
/// ```
pub(crate) fn raise_changed_versions_on_merge(
    session: &Session,
    root: &Path,
    git_dir: &Path,
    common_dir: &Path,
    head: &str,
    tree: &str,
    touched: &[Vec<u8>],
) -> Result<String, String> {
    if !checkout_is_main(git_dir) {
        return Ok(String::from(tree));
    }
    let loaded = match load_repository_config(root) {
        Ok(found) => found,
        Err(error) => {
            return Err(error.message);
        }
    };
    if loaded
        .config
        .policies
        .setting(PolicyId::ChangedPackageVersionBump)
        .severity
        == Severity::Off
    {
        return Ok(String::from(tree));
    }
    let dependent_enabled: bool = loaded
        .config
        .policies
        .setting(PolicyId::DependentVersionBump)
        .severity
        != Severity::Off;
    let Some(base_commit) = parse_object_id(head.as_bytes()) else {
        return Err(format!(
            "the merge's first parent {head} is not an object name"
        ));
    };
    let Some(tree_oid) = parse_object_id(tree.as_bytes()) else {
        return Err(format!("the merge tree {tree} is not an object name"));
    };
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
    let result: Result<String, String> = (|| {
        private_git(session, index.as_path(), &["read-tree", tree], None)?;
        let mut store: CandidateStore = CandidateStore::new(
            session.context.real_git.as_path(),
            session.context.global_prefix.as_slice(),
            session.context.overlay.as_slice(),
        );
        let (candidate, base): (Rc<CandidateVersion>, Rc<CandidateVersion>) =
            workspace_for(&mut store, &tree_oid, &base_commit)?;
        let mut paths: Vec<Vec<u8>> = changed_paths(candidate.as_ref(), base.as_ref());
        for path in touched {
            if !paths.iter().any(|known: &Vec<u8>| return known == path) {
                paths.push(path.clone());
            }
        }
        if !touches_package(paths.as_slice()) {
            return Ok(String::from(tree));
        }
        let mut workspace: MergeWorkspace<'_> = MergeWorkspace {
            store: &mut store,
            candidate: Rc::clone(&candidate),
            base: Rc::clone(&base),
        };
        let direct: ChangedPackagePlanOutcome =
            match plan_changed_package_bumps(&mut workspace, paths.as_slice()) {
                Ok(found) => found,
                Err(error) => {
                    return Err(plan_error_message_for(
                        CHANGED_PACKAGE_VERSION_POLICY_NAME,
                        &error,
                    ));
                }
            };
        let direct_bumps: Vec<ManifestBump> = match direct {
            ChangedPackagePlanOutcome::Unsupported(unsupported) => {
                return Err(unsupported_message(&unsupported));
            }
            ChangedPackagePlanOutcome::Planned(plan) => plan.bumps,
        };
        let tree_after_direct: String =
            write_tree_with(session, index.as_path(), direct_bumps.as_slice())?;
        if !dependent_enabled {
            return Ok(tree_after_direct);
        }
        let Some(tree_after_direct_oid) = parse_object_id(tree_after_direct.as_bytes()) else {
            return Err(String::from("git write-tree printed a malformed tree name"));
        };
        let mut dependent_store: CandidateStore = CandidateStore::new(
            session.context.real_git.as_path(),
            session.context.global_prefix.as_slice(),
            session.context.overlay.as_slice(),
        );
        let (dependent_candidate, dependent_base): (Rc<CandidateVersion>, Rc<CandidateVersion>) =
            workspace_for(&mut dependent_store, &tree_after_direct_oid, &base_commit)?;
        let mut dependent_workspace: MergeWorkspace<'_> = MergeWorkspace {
            store: &mut dependent_store,
            candidate: Rc::clone(&dependent_candidate),
            base: Rc::clone(&dependent_base),
        };
        let dependent_bumps: Vec<ManifestBump> =
            match plan_workspace_bumps(&mut dependent_workspace) {
                Ok(PlanOutcome::Planned(plan)) => plan.bumps,
                Ok(PlanOutcome::Unsupported(unsupported)) => {
                    return Err(unsupported_message(&unsupported));
                }
                Err(error) => {
                    return Err(plan_error_message_for(
                        CHANGED_PACKAGE_VERSION_POLICY_NAME,
                        &error,
                    ));
                }
            };
        return write_tree_with(session, index.as_path(), dependent_bumps.as_slice());
    })();
    let _ = remove_within(scratch.as_path(), SCRATCH_REMOVAL_CEILING);
    return result;
}
