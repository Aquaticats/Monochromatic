//! What:
//!  The questions this policy asks chromapm's `catalog-specifiers` command:
//!  the changed paths,
//!  the tracked path list,
//!  the framed snapshot bytes of the paths chromapm wants,
//!  and the command and bounds every run takes.
//! Why:
//!  Chromapm owns the rule,
//!  its file names and its wording,
//!  so this policy gives it only paths from the commit's snapshot and those paths' bytes,
//!  never the working folder's files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const changed = changedPathsInput(version);
//! // const frames = framesInput(content, lifecycle, version, wanted);
//! // const command = chromapmCommand(folder, extra, environment);
//! ```

/// Import the candidate's mode.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
/// Import the candidate change kinds.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_diff_records::CandidateChange;
/// Import the candidate type.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_candidate_version::{
    Candidate,
    CandidateVersion,
};
/// Import the repository location.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
/// Import the repository location's common directory.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::common_directory;
/// Import the lifecycle's candidates.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    ContentState,
    LifecycleContent,
};
/// Import the policy outcome type.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
/// Import the snapshot candidates shared with the policy.
use super::policy_catalog_specifiers_snapshot::snapshot_candidates;
/// Import the not-checked outcome.
use super::policy_catalog_specifiers_answer::not_checked;
/// Import the environment's one variable lookup.
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value;
/// Import where a short-lived tracked path list sits.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places_repository::prepare_repository_scratch_for_a_commit;
/// Import the unique scratch name.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// Import the program's scratch place names.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SCRATCH_PLACES;
/// Import the command the repair tool runs.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_answers::ToolCommand;
/// Import the command's bounds.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_answers::ToolLimits;
/// Import the repair's own two bounds.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::{
    REPAIR_TOOL_CEILING,
    TOOL_QUIET_WINDOW,
};
/// Import the program's bounds the repair shares.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    CONNECTED_PUSH_QUIET_WINDOW,
    REPAIR_NOTICE_WRITE_CEILING,
    REPAIR_TOOL_NOTICE_AFTER,
    REPAIR_TOOL_START_CEILING,
};
/// Import `OsString` for raw argument and path bytes.
use std::ffi::OsString;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import `HashMap` for snapshot candidates by path (sibling `BTreeMap` keeps keys sorted).
/// Why:
/// each wanted path finds its snapshot candidate once,
/// in any order.
use std::collections::HashMap;

/// What:
///  Whether a changed candidate exists in the snapshot with bytes to frame.
/// Why:
///   A deletion has no content,
///  and a submodule entry has no blob here,
///  so both are absent frames and report nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const present = candidate.change !== 'deleted' && candidate.mode !== 'gitlink';
/// ```
fn has_bytes(candidate: &Candidate) -> bool {
    if candidate.change == CandidateChange::Deleted {
        return false;
    }
    return candidate.mode != CandidateMode::Gitlink;
}

/// Append one byte string as an eight-byte big-endian length and its bytes.
fn push_blob(
    stream: &mut Vec<u8>,
    bytes: &[u8],
) -> Result<(), String> {
    let length: u64 = match u64::try_from(bytes.len()) {
        Ok(fit) => fit,
        Err(error) => return Err(format!("the byte count does not fit a frame: {error}")),
    };
    stream.extend_from_slice(&length.to_be_bytes());
    stream.extend_from_slice(bytes);
    return Ok(());
}

/// The changed paths,
/// each ended by a NUL byte,
/// as `--which` reads them.
pub(super) fn changed_paths_input(version: &CandidateVersion) -> Vec<u8> {
    let mut stream: Vec<u8> = Vec::new();
    for candidate in version.candidates() {
        stream.extend_from_slice(candidate.path.as_slice());
        stream.push(0);
    }
    return stream;
}

/// The framed snapshot bytes of every wanted path,
/// with presence bytes.
pub(super) fn frames_input(
    content: &mut ContentState,
    lifecycle: &LifecycleContent,
    version: &CandidateVersion,
    wanted: &[Vec<u8>],
) -> Result<Vec<u8>, PolicyOutcome> {
    let mut missing: Vec<Vec<u8>> = Vec::new();
    for path in wanted {
        let in_version: bool = match version.candidate_at_path(path) {
            Some(candidate) => has_bytes(candidate),
            None => false,
        };
        if !in_version {
            missing.push(path.clone());
        }
    }
    let snapshot: Vec<Candidate> = snapshot_candidates(content, lifecycle, missing.as_slice())?;
    let mut by_path: HashMap<Vec<u8>, Candidate> = HashMap::new();
    for candidate in snapshot {
        by_path.insert(candidate.path.clone(), candidate);
    }
    let mut stream: Vec<u8> = Vec::new();
    for path in wanted {
        push_blob(&mut stream, path.as_slice()).map_err(not_checked)?;
        let chosen: Option<Candidate> = match version.candidate_at_path(path) {
            Some(candidate) if has_bytes(candidate) => Some(candidate.clone()),
            Some(_) => None,
            None => by_path.get(path).cloned(),
        };
        let Some(candidate) = chosen else {
            stream.push(0);
            continue;
        };
        stream.push(1);
        let bytes = content.bytes(&candidate)?;
        push_blob(&mut stream, bytes.as_ref()).map_err(not_checked)?;
    }
    return Ok(stream);
}

/// The command chromapm is given for `folder`,
/// with its extra arguments.
pub(super) fn chromapm_command(
    folder: &Path,
    extra: Vec<OsString>,
    environment: &[(OsString, OsString)],
) -> ToolCommand {
    let mut arguments: Vec<OsString> = vec![
        OsString::from("catalog-specifiers"),
        OsString::from("--folder"),
        folder.as_os_str().to_os_string(),
    ];
    arguments.extend(extra);
    let mut set: Vec<(OsString, OsString)> = Vec::new();
    if let Some(path) = environment_value(environment, "PATH") {
        set.push((OsString::from("PATH"), path));
    }
    return ToolCommand {
        arguments,
        directory: folder.to_path_buf(),
        set,
    };
}

/// The bounds every chromapm run takes.
pub(super) fn tool_limits() -> ToolLimits {
    return ToolLimits {
        window: TOOL_QUIET_WINDOW,
        connected_window: CONNECTED_PUSH_QUIET_WINDOW,
        ceiling: REPAIR_TOOL_CEILING,
        notice_after: REPAIR_TOOL_NOTICE_AFTER,
        start: REPAIR_TOOL_START_CEILING,
        notice_write_ceiling: REPAIR_NOTICE_WRITE_CEILING,
    };
}

/// Write every tracked path as a NUL-ended list into the repository scratch folder.
pub(super) fn all_tracked_file(
    location: &RepositoryLocation,
    paths: &[Vec<u8>],
) -> Result<PathBuf, PolicyOutcome> {
    let Some(common) = common_directory(&location.identity) else {
        return Err(not_checked(String::from(
            "this command stands in no repository to name as the tracked paths' folder",
        )));
    };
    let directory: PathBuf = match prepare_repository_scratch_for_a_commit(common, SCRATCH_PLACES) {
        Ok(found) => found,
        Err(error) => {
            return Err(not_checked(format!(
                "the scratch folder for the tracked path list could not be made: {error}"
            )));
        }
    };
    let unique: String = match random_uuid() {
        Ok(found) => found,
        Err(error) => {
            return Err(not_checked(format!(
                "a unique name for the tracked path list could not be made: {}",
                error.0
            )));
        }
    };
    let path: PathBuf = directory.join(format!("catalog-specifiers-{unique}.paths"));
    let mut bytes: Vec<u8> = Vec::new();
    for tracked in paths {
        bytes.extend_from_slice(tracked.as_slice());
        bytes.push(0);
    }
    if let Err(error) = std::fs::write(path.as_path(), bytes.as_slice()) {
        return Err(not_checked(format!(
            "the tracked path list could not be written: {error}"
        )));
    }
    return Ok(path);
}
