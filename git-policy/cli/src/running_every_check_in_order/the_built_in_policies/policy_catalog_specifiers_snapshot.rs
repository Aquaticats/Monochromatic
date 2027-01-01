//! What:
//! The paths one lifecycle's snapshot holds,
//! and the candidates of the paths chromapm asks for.
//! Why:
//! chromapm names the files whose bytes its catalog check wants,
//! so this policy asks the commit snapshot for any path it names,
//! never knowing a manifest or workspace file name itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const paths = snapshotPaths(content, lifecycle);
//! // const candidates = snapshotCandidates(content, lifecycle, wantedPaths);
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
/// Import how many pathspecs one Git command takes.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::paths_per_git_command::PATHSPEC_CHUNK_SIZE;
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
/// `OsString` is owned operating-system text;
/// the literal pathspecs are passed to Git through it.
use std::ffi::OsString;
/// `HashSet` is a growable set of unique values (sibling `BTreeSet` keeps them ordered).
/// Why:
/// only the paths chromapm asked for and each one once are kept.
use std::collections::HashSet;
/// `Rc<T>` is a shared,
/// read-only handle.
use std::rc::Rc;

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
fn snapshot_not_prepared() -> PolicyOutcome {
    return PolicyOutcome::Failed {
        code: EngineFailureCode::ContentUnavailable,
        message: String::from(
            "monochromatic-git-policy-cli read a snapshot path before the candidates were prepared; this is a defect in monochromatic-git-policy-cli.",
        ),
        path: None,
    };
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

/// What:
/// Every tracked path of the lifecycle's snapshot.
/// Why:
/// chromapm's second `--which` call takes every tracked path when the workspace file changed,
/// so the policy lists what the same index or tree holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function snapshotPaths(content, lifecycle): Buffer[] {
///   const records = request.kind === 'landed' ? commitTreeRecords(request.commit) : stageRecords(':/');
///   return records.map((record) => record.path);
/// }
/// ```
pub(crate) fn snapshot_paths(
    content: &mut ContentState,
    lifecycle: &LifecycleContent,
) -> Result<Vec<Vec<u8>>, PolicyOutcome> {
    let LifecycleContent::Requested(request) = lifecycle else {
        return Ok(Vec::new());
    };
    let Some((store, _corrected)) = content.store_with_corrections() else {
        return Err(snapshot_not_prepared());
    };
    let mut paths: Vec<Vec<u8>> = Vec::new();
    match request {
        CandidateRequest::Add(_)
        | CandidateRequest::Direct(_)
        | CandidateRequest::Staged(_)
        | CandidateRequest::StagedAtBase {
            ..
        } => {
            let whole: [OsString; 1] = [OsString::from(":/")];
            let entries: Vec<StageRecord> = store.stage_records(&whole).map_err(content_error)?;
            for entry in entries {
                if entry.stage == 0 {
                    paths.push(entry.path);
                }
            }
        }
        CandidateRequest::Landed(commit) => {
            let entries: Vec<TreeRecord> =
                store.commit_tree_records(commit).map_err(content_error)?;
            for entry in entries {
                paths.push(entry.path);
            }
        }
        CandidateRequest::Pushed(_) => {}
    }
    return Ok(paths);
}

/// What:
/// The candidates the same snapshot holds for `paths`.
/// Why:
/// A wanted path need not be among the changed ones,
/// so its bytes come from the index or tree of the same commit,
/// never from the working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function snapshotCandidates(content, lifecycle, paths): Candidate[] {
///   const records = request.kind === 'landed' ? treeRecords(request.commit) : stageRecords(literalPathspecs(paths));
///   return records.filter((record) => record.mode !== 'gitlink' && paths.includes(record.path));
/// }
/// ```
pub(crate) fn snapshot_candidates(
    content: &mut ContentState,
    lifecycle: &LifecycleContent,
    paths: &[Vec<u8>],
) -> Result<Vec<Candidate>, PolicyOutcome> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let LifecycleContent::Requested(request) = lifecycle else {
        return Ok(Vec::new());
    };
    let Some((store, _corrected)) = content.store_with_corrections() else {
        return Err(snapshot_not_prepared());
    };
    let wanted: HashSet<&[u8]> = paths.iter().map(Vec::as_slice).collect();
    let mut records: Vec<CandidateRecord> = Vec::new();
    let mut seen: HashSet<Vec<u8>> = HashSet::new();
    match request {
        CandidateRequest::Add(_)
        | CandidateRequest::Direct(_)
        | CandidateRequest::Staged(_)
        | CandidateRequest::StagedAtBase {
            ..
        } => {
            let mut pathspecs: Vec<OsString> = Vec::new();
            for path in paths {
                if let Some(pathspec) = literal_pathspec(path.as_slice()) {
                    pathspecs.push(pathspec);
                }
            }
            for chunk in pathspecs.chunks(PATHSPEC_CHUNK_SIZE) {
                let entries: Vec<StageRecord> =
                    store.stage_records(chunk).map_err(content_error)?;
                for entry in entries {
                    if entry.stage != 0
                        || entry.mode == CandidateMode::Gitlink
                        || !wanted.contains(entry.path.as_slice())
                    {
                        continue;
                    }
                    if seen.insert(entry.path.clone()) {
                        records.push(record_candidate(entry.path, entry.mode, entry.object));
                    }
                }
            }
        }
        CandidateRequest::Landed(commit) => {
            let entries: Vec<TreeRecord> =
                store.commit_tree_records(commit).map_err(content_error)?;
            for entry in entries {
                if entry.mode == CandidateMode::Gitlink || !wanted.contains(entry.path.as_slice()) {
                    continue;
                }
                if seen.insert(entry.path.clone()) {
                    records.push(record_candidate(entry.path, entry.mode, entry.object));
                }
            }
        }
        CandidateRequest::Pushed(_) => {}
    }
    if records.is_empty() {
        return Ok(Vec::new());
    }
    let version: Rc<CandidateVersion> = store.derived_version(records);
    return Ok(version.candidates().to_vec());
}
