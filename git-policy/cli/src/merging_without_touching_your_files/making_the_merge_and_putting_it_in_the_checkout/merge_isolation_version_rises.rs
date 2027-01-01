//! What:
//!  Raise the versions of registry packages whose shipped content changed in a merge landing on `main`,
//!  then raise their dependents.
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

/// Import the question whether the environment names another store for references or objects.
/// What:
///  A function of this package;
///  it reads three variables of Git's.
/// Why:
///  The checked-out branch of a moved ref store is Git's to say.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { environmentNamesAnotherStore } from './whether-the-refs-or-objects-are-kept-elsewhere';
/// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::whether_the_refs_or_objects_are_kept_elsewhere::environment_names_another_store;
/// Import the context every Git start of the wrapper is made with.
/// What:
///  `GitContext` holds the real Git's path,
///  the overlay of settings and the global options.
/// Why:
///  The branch is Git's to say when the environment moves the ref store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GitContext } from './transaction-git-request-and-reply-types';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Import the one-start Git question.
/// What:
///  `probe` runs Git once with the caller's context and returns whatever it answered.
/// Why:
///  The branch is Git's to say when the environment moves the ref store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { probe } from './capture-invocation-git-questions';
/// ```
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation_git_questions::probe;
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
/// import { ContentUnavailable, TrackedMode, TrackedPath, WorkspaceContent } from 'monochromatic_dependent_version_bump_check/planning_version_bumps_of_dependents/dependent_version_content';
/// ```
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_content::{
    ContentUnavailable,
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
///  The candidate store,
///  records and versions.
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
use super::merge_isolation_version_rises_tracked_mode::tracked_mode;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::{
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
/// The tree listing record a version is built from.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_tree_listings::TreeRecord;
/// What:
///  The immutable candidate version.
/// Why:
///  The seam answers candidate and base bytes from the two versions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CandidateVersion } from '../reading_what_a_commit_would_save/reading_the_bytes_a_commit_would_save/one_candidate_version';
/// ```
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_candidate_version::CandidateVersion;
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
///  The merge reads whether the new policy and the dependent policy run.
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
///  The scratch tree and private index of one merge tree rewrite.
/// Why:
///  Each rewrite stage writes corrections through the same private-index helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TreeRewrite } from './merge_isolation_version_rises_tree';
/// ```
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::merge_isolation_version_rises_tree::{
    TreeRewrite,
    touches_package,
};
/// What:
///  The private-index writer the merge's caller hands in.
/// Why:
///  The write stays the commit path's own,
///  and this folder does not import that path's folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WriteTheCorrections } from '../../running_the_real_git_program/the_merge_command_line_its_values_and_the_record_of_a_persons_work/merge_isolation_run_types';
/// ```
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::WriteTheCorrections;
/// Borrowed and owned filesystem paths.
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
///  Turn a tree listing into records a version keeps.
/// Why:
///  A tree listing marks every file added;
///  the version only needs path,
///  mode and object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const versionRecords = (treeRecords) => treeRecords.map((entry) => ({ path: entry.path, mode: entry.mode, change: 'modified', object: entry.object }));
/// ```
fn version_records(entries: &[TreeRecord]) -> Vec<CandidateRecord> {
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
/// function workspaceFor(store, tree, baseCommit) { ... }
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
    let base_records: Vec<TreeRecord> = match store.commit_tree_records(base_commit) {
        Ok(found) => found,
        Err(error) => return Err(error.message.clone()),
    };
    let base: Rc<CandidateVersion> =
        store.derived_version(version_records(base_records.as_slice()));
    return Ok((candidate, base));
}

/// What:
///  Whether the worktree's checked-out branch is `main`.
/// Why:
///  Versions rise only for commits landing on `main`.
///  The `HEAD` file answers unless the environment names another store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const onMain = (gitDir) => readFileSync(join(gitDir, 'HEAD'), 'utf8').trim() === 'ref: refs/heads/main';
/// ```
fn checkout_is_main(
    git_dir: &Path,
    context: &GitContext,
    root: &Path,
) -> bool {
    // Under a variable that moves the ref store the file is not the `HEAD` Git reads, so Git answers.
    if environment_names_another_store() {
        // `let ... else` leaves with `false` when Git could not be started.
        let Ok(answer) = probe(context, root, &["symbolic-ref", "--quiet", "HEAD"]) else {
            return false;
        };
        return answer.stdout.trim_ascii_end() == b"refs/heads/main";
    }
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
///  a merge off `main`,
///  a disabled policy and a merge with no package path change return the original tree untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function raise_changed_versions_on_merge({ session, root, gitDir, commonDir, head, tree, touched }): Promise<string>;
/// ```
pub(crate) fn raise_changed_versions_on_merge(
    session: &Session,
    root: &Path,
    git_dir: &Path,
    common_dir: &Path,
    head: &str,
    tree: &str,
    touched: &[Vec<u8>],
    write_corrections: WriteTheCorrections<'_>,
) -> Result<String, String> {
    if !checkout_is_main(git_dir, &session.context, root) {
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
    if !touches_package(touched) {
        return Ok(String::from(tree));
    }
    let Some(base_commit) = parse_object_id(head.as_bytes()) else {
        return Err(format!(
            "the merge's first parent {head} is not an object name"
        ));
    };
    let Some(tree_oid) = parse_object_id(tree.as_bytes()) else {
        return Err(format!("the merge tree {tree} is not an object name"));
    };
    let rewrite: TreeRewrite = TreeRewrite::begin(session, root, common_dir, git_dir)?;
    rewrite.start(tree)?;
    let mut store: CandidateStore = CandidateStore::new(
        session.context.real_git.as_path(),
        session.context.global_prefix.as_slice(),
        session.context.overlay.as_slice(),
    );
    let (candidate, base): (Rc<CandidateVersion>, Rc<CandidateVersion>) =
        workspace_for(&mut store, &tree_oid, &base_commit)?;
    let paths: Vec<Vec<u8>> = changed_paths(candidate.as_ref(), base.as_ref());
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
        rewrite.write_tree_with(direct_bumps.as_slice(), write_corrections)?;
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
    let dependent_bumps: Vec<ManifestBump> = match plan_workspace_bumps(&mut dependent_workspace) {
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
    return rewrite.write_tree_with(dependent_bumps.as_slice(), write_corrections);
}

/// Controls of the reader under the variables that name another store.
#[cfg(test)]
#[path = "merge_isolation_version_rises_store_variable_tests.rs"]
mod store_variable_tests;
