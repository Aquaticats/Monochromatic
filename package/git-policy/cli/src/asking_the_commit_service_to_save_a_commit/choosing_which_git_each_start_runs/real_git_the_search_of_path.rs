//! What:
//!  The search of PATH for the real Git a start runs:
//!  the ordered candidates every PATH directory and every conventional
//!  location contribute,
//!  and the first candidate that is not this wrapper.
//! Why:
//!  The wrapper is installed as `git` ahead of real Git,
//!  so forwarding needs a search that skips itself and counts what it skipped;
//!  the candidates it weighs,
//!  the lookup rules it follows and the verdict it hands back
//!  are the file before this one,
//!  and nothing of this file is named there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const gitPath = searchPathForRealGit(processResolutionInputs()); // '/usr/bin/git'
//! ```

/// The candidates one start compares,
/// and the verdict when none of them can act as Git.
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::{
    RealGitNotFound,
    ResolutionInputs,
    SearchedCandidate,
    candidate_identity,
    common_git_paths,
    executable_names,
    lexically_tidied,
};
/// The verdict about one candidate,
/// which decides whether the search goes on.
use crate::running_the_real_git_program::deciding_whether_one_path_entry_is_the_real_git::deciding_if_a_path_is_real_git::{
    CandidateKind,
    classify_candidate,
};
/// What:
///  `OsString` is owned operating-system text of raw OS bytes (siblings `&str`/`String`
///       must be UTF-8).
/// Why:
///   An executable name is joined onto a directory that need not be UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node strings; no byte-preserving equivalent.
/// ```
use std::ffi::OsString;
/// `PathBuf` is an owned filesystem path made of the same raw bytes (borrowed sibling `Path`).
use std::path::PathBuf;

/// What:
///  Build the ordered,
///  de-duplicated list of absolute candidates.
/// Why:
///   Every PATH directory contributes each executable name in order;
///  conventional
///       locations that PATH exposes are promoted to the front in their PATH spelling.
///       Relative PATH entries are resolved against the current directory,
///  as a shell does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function candidateSequence(inputs: ResolutionInputs): string[];
/// ```
pub fn candidate_sequence(inputs: &ResolutionInputs) -> Vec<PathBuf> {
    let names: Vec<OsString> =
        executable_names(inputs.platform, inputs.path_extensions.as_os_str());
    let mut path_candidates: Vec<PathBuf> = Vec::<PathBuf>::new();
    // `std::env::split_paths` cuts PATH by the host platform's separator.
    for directory in std::env::split_paths(inputs.path.as_os_str()) {
        for name in &names {
            // `.join` appends a segment; an absolute `directory` replaces the base.
            let candidate: PathBuf = inputs.current_directory.join(&directory).join(name);
            path_candidates.push(lexically_tidied(candidate.as_path()));
        }
    }
    let mut sequence: Vec<PathBuf> = Vec::<PathBuf>::new();
    for common in &inputs.common_paths {
        let wanted: OsString = candidate_identity(common.as_path(), inputs.platform);
        for candidate in &path_candidates {
            if candidate_identity(candidate.as_path(), inputs.platform) == wanted
                && !sequence.contains(candidate)
            {
                // `.clone()` copies the path so both lists own their entries.
                sequence.push(candidate.clone());
            }
        }
    }
    for candidate in path_candidates {
        if !sequence.contains(&candidate) {
            sequence.push(candidate);
        }
    }
    return sequence;
}

/// What:
///  Select the first `PATH` candidate that is real Git.
///       `Result<PathBuf, RealGitNotFound>` is the selected path or the typed failure.
/// Why:
///   Wrappers are skipped and counted,
///  unusable entries are skipped,
///  and the
///       first remaining candidate in priority order is forwarded to.
///  This is the search of `PATH` alone;
///  every start of Git goes through `resolve_real_git`,
///  which adds the recorded fallback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function searchPathForRealGit(inputs: ResolutionInputs): string;
/// ```
pub fn search_path_for_real_git(inputs: &ResolutionInputs) -> Result<PathBuf, RealGitNotFound> {
    let candidates: Vec<PathBuf> = candidate_sequence(inputs);
    let mut skipped_wrapper_count: usize = 0;
    // `mut` lets the loop record each verdict for the failure message.
    let mut searched: Vec<SearchedCandidate> = Vec::<SearchedCandidate>::new();
    for candidate in &candidates {
        let kind: CandidateKind =
            classify_candidate(candidate.as_path(), inputs.own_executable.as_path());
        if kind == CandidateKind::RealGit {
            // `Ok(...)` is the success variant carrying an owned copy of the path.
            return Ok(candidate.clone());
        }
        if kind == CandidateKind::Wrapper {
            skipped_wrapper_count += 1;
        }
        searched.push(SearchedCandidate {
            path: candidate.clone(),
            kind,
        });
    }
    // `Err(...)` is the failure variant carrying the evidence: counts, every verdict and the PATH read.
    return Err(RealGitNotFound {
        candidate_count: candidates.len(),
        skipped_wrapper_count,
        searched,
        path: inputs.path.clone(),
        recorded: None,
    });
}
