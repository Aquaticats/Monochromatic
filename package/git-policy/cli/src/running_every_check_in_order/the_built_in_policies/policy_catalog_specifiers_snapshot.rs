//! What:
//! The workspace file and the tracked manifests of one lifecycle's snapshot:
//! the index entries or commit tree records of the same commit,
//! read through the candidate store and its generation.
//! Why:
//! A manifest is judged with the `pnpm-workspace.yaml` of its own commit,
//! never with the working folder's copy,
//! and a commit whose workspace file changed also judges every tracked manifest of that snapshot.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const candidates = snapshotCandidates(content, lifecycle, path, manifestOnly);
//! // const workspace = await loadWorkspaceBytes(content, lifecycle, version);
//! ```

/// Import the candidate's mode and validated object name.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::{
    CandidateMode,
    ObjectId,
};
/// Import the candidate change kinds and record type.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_diff_records::{
    CandidateChange,
    CandidateRecord,
};
/// Import the index stage record type.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_stage_records::StageRecord;
/// Import the commit tree record type.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_tree_listings::TreeRecord;
/// Import the candidate and version types.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_candidate_version::{
    Candidate,
    CandidateVersion,
};
/// Import what one lifecycle asks for.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
/// Import the literal pathspec helper for one repository path.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidate_prediction_listings::literal_pathspec;
/// Import the failure type of a candidate listing.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::failures_of_reading_candidates::CandidateError;
/// Import the engine failure codes for a snapshot that could not be read.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::EngineFailureCode;
/// Import the lifecycle's candidate state.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    ContentState,
    LifecycleContent,
};
/// Import the policy outcome type.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
/// Import whether one byte is `/`,
/// the separator of Git pathnames.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_slash;
/// `OsString` is owned operating-system text;
/// the whole-index pathspec is passed to Git through it.
use std::ffi::OsString;
/// `Rc<T>` is a shared,
/// read-only handle.
use std::rc::Rc;

/// The workspace file whose catalog and patterns judge a reference.
pub(crate) const WORKSPACE_FILE_NAME: &[u8] = b"pnpm-workspace.yaml";

/// The manifest file name whose catalog references are judged.
const MANIFEST_FILE_NAME: &[u8] = b"package.json";

/// The last segment of a Git pathname.
/// `.rsplit(..).next()` yields the piece after the final separator,
/// or the whole path when it has none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const basename = (path: Uint8Array) => path.slice(path.lastIndexOf(0x2f) + 1);
/// ```
pub(crate) fn file_name(path: &[u8]) -> &[u8] {
    return path.rsplit(is_slash).next().unwrap_or(path);
}

/// The engine outcome of a listing that could not be read.
/// Why:
/// A snapshot listing is content the check needs,
/// so an unreadable listing is `content-unavailable`,
/// never a clean result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const contentError = (error: CandidateError): PolicyOutcome => ({ kind: 'failed', code: 'content-unavailable', message: error.message });
/// ```
fn content_error(error: CandidateError) -> PolicyOutcome {
    return PolicyOutcome::Failed {
        code: EngineFailureCode::ContentUnavailable,
        message: error.message,
        path: None,
    };
}

/// The error outcome for a snapshot read made before candidates were prepared.
/// Why:
/// Only a defect in this policy can reach it,
/// and it still must not look clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notPrepared = (): PolicyOutcome => ({ kind: 'failed', code: 'content-unavailable', message: '...' });
/// ```
fn workspace_not_prepared() -> PolicyOutcome {
    return PolicyOutcome::Failed {
        code: EngineFailureCode::ContentUnavailable,
        message: String::from(
            "monochromatic-git-policy-cli read pnpm-workspace.yaml before the candidates were prepared; this is a defect in monochromatic-git-policy-cli.",
        ),
        path: None,
    };
}

/// Whether a snapshot path is the one requested:
/// one exact path when `only_path` is present,
/// otherwise every `package.json` when `manifest_only` is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isWanted = (path: Buffer, onlyPath?: Buffer, manifestOnly = false): boolean => onlyPath !== undefined ? path.equals(onlyPath) : manifestOnly && basename(path) === 'package.json';
/// ```
fn is_wanted(
    path: &[u8],
    only_path: Option<&[u8]>,
    manifest_only: bool,
) -> bool {
    if let Some(target) = only_path {
        return path == target;
    }
    return manifest_only && file_name(path) == MANIFEST_FILE_NAME;
}

/// A candidate record for one snapshot entry.
/// Why:
/// Index and tree entries both carry the path,
/// mode and object a candidate needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordCandidate = (path: Buffer, mode: CandidateMode, object: ObjectId) => ({ path, mode, change: 'modified', object });
/// ```
fn record_candidate(
    path: Vec<u8>,
    mode: CandidateMode,
    object: ObjectId,
) -> CandidateRecord {
    return CandidateRecord {
        path,
        mode,
        change: CandidateChange::Modified,
        object: Some(object),
    };
}

/// The candidate records a commit tree holds for the wanted paths.
/// Why:
/// Landed commits and pushed commits both read their tree entries through this filter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const treeRecordsOf = (entries: TreeRecord[], onlyPath?: Buffer, manifestOnly = false): CandidateRecord[] => entries.filter((entry) => entry.mode !== 'gitlink' && isWanted(entry.path, onlyPath, manifestOnly)).map(recordCandidate);
/// ```
fn tree_records_of(
    entries: Vec<TreeRecord>,
    only_path: Option<&[u8]>,
    manifest_only: bool,
) -> Vec<CandidateRecord> {
    let mut kept: Vec<CandidateRecord> = Vec::new();
    for entry in entries {
        if entry.mode == CandidateMode::Gitlink
            || !is_wanted(entry.path.as_slice(), only_path, manifest_only)
        {
            continue;
        }
        kept.push(record_candidate(entry.path, entry.mode, entry.object));
    }
    return kept;
}

/// What:
/// The candidates the same snapshot as the lifecycle holds for one path or for every `package.json`.
/// `only_path` names one repository-relative path;
/// `None` with `manifest_only` names every manifest.
/// Why:
/// A commit's candidates list only the changed paths,
/// so the workspace file and a manifest whose catalog entry was removed from it are read from the index or tree of that same snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function snapshotCandidates(content, lifecycle, onlyPath, manifestOnly): Candidate[] {
///   const records = lifecycle.kind === 'commit' ? treeRecords(...) : stageRecords(...);
///   return records.filter(pathMatches).map(record => ({ ...record }));
/// }
/// ```
pub(crate) fn snapshot_candidates(
    content: &mut ContentState,
    lifecycle: &LifecycleContent,
    only_path: Option<&[u8]>,
    manifest_only: bool,
) -> Result<Vec<Candidate>, PolicyOutcome> {
    let records: Vec<CandidateRecord> = {
        let LifecycleContent::Requested(request) = lifecycle else {
            return Ok(Vec::new());
        };
        let Some((store, _corrected)) = content.store_with_corrections() else {
            return Err(workspace_not_prepared());
        };
        match request {
            CandidateRequest::Add(_)
            | CandidateRequest::Direct(_)
            | CandidateRequest::Staged(_)
            | CandidateRequest::StagedAtBase {
                ..
            } => {
                let pathspec: OsString = match only_path {
                    Some(target) => match literal_pathspec(target) {
                        Some(built) => built,
                        None => return Ok(Vec::new()),
                    },
                    None => OsString::from(":/"),
                };
                let entries: Vec<StageRecord> =
                    store.stage_records(&[pathspec]).map_err(content_error)?;
                let mut kept: Vec<CandidateRecord> = Vec::new();
                for entry in entries {
                    if entry.stage != 0
                        || entry.mode == CandidateMode::Gitlink
                        || !is_wanted(entry.path.as_slice(), only_path, manifest_only)
                    {
                        continue;
                    }
                    kept.push(record_candidate(entry.path, entry.mode, entry.object));
                }
                kept
            }
            CandidateRequest::Landed(commit) => {
                let entries = store.commit_tree_records(commit).map_err(content_error)?;
                tree_records_of(entries, only_path, manifest_only)
            }
            CandidateRequest::Pushed(scope) => {
                if let Some(tree) = scope.trees.first() {
                    match store.tree_records(tree) {
                        Ok(listed) => {
                            let mut kept: Vec<CandidateRecord> = Vec::new();
                            for record in listed {
                                if record.mode == CandidateMode::Gitlink
                                    || !is_wanted(record.path.as_slice(), only_path, manifest_only)
                                {
                                    continue;
                                }
                                kept.push(record);
                            }
                            kept
                        }
                        Err(error) => return Err(content_error(error)),
                    }
                } else if let Some(commit) = scope.commits.first() {
                    let entries = store.commit_tree_records(commit).map_err(content_error)?;
                    tree_records_of(entries, only_path, manifest_only)
                } else {
                    Vec::new()
                }
            }
        }
    };
    if records.is_empty() {
        return Ok(Vec::new());
    }
    let Some((store, _corrected)) = content.store_with_corrections() else {
        return Err(workspace_not_prepared());
    };
    let version: Rc<CandidateVersion> = store.derived_version(records);
    return Ok(version.candidates().to_vec());
}

/// What:
/// The bytes of `pnpm-workspace.yaml` from the snapshot the lifecycle judges.
/// `Ok(None)` means that snapshot has no workspace file.
/// Why:
/// A manifest is judged with the workspace file of the same commit,
/// never with the worktree's copy when the two differ.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workspaceBytes(content, lifecycle, version): Uint8Array | undefined { const c = version.candidateAtPath('pnpm-workspace.yaml'); if (c) return c.change === 'deleted' ? undefined : content.bytes(c); return snapshotCandidates(content, lifecycle, 'pnpm-workspace.yaml', false)[0]?.bytes; }
/// ```
pub(crate) fn load_workspace_bytes(
    content: &mut ContentState,
    lifecycle: &LifecycleContent,
    version: &CandidateVersion,
) -> Result<Option<Rc<[u8]>>, PolicyOutcome> {
    if let Some(candidate) = version.candidate_at_path(WORKSPACE_FILE_NAME) {
        if candidate.change == CandidateChange::Deleted {
            return Ok(None);
        }
        return content.bytes(candidate).map(Some);
    }
    let snapshot: Vec<Candidate> =
        snapshot_candidates(content, lifecycle, Some(WORKSPACE_FILE_NAME), false)?;
    let Some(candidate) = snapshot.first() else {
        return Ok(None);
    };
    return content.bytes(candidate).map(Some);
}
