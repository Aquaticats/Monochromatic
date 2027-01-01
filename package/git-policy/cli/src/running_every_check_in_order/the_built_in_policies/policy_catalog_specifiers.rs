//! What:
//!  The optional `mono/catalog-specifiers` policy,
//!  which asks chromapm's `catalog-specifiers` command in its two calls:
//! `--which` names the files chromapm wants,
//!  and the plain call judges their framed snapshot bytes and prints findings.
//! Why:
//!  The rule,
//! its file names and its wording belong to chromapm,
//!  so this policy gives it only paths from the commit's snapshot and those paths' bytes,
//!  never the working folder's files,
//!  and turns its JSON lines into the engine's findings.
//!  A commit whose changed files chromapm wants nothing of costs one start.
//!  When chromapm is absent,
//!  too old to know the command or answers an error,
//!  the commit goes on and one line says the rule was not checked and why.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const wanted = askChromapmWhich(changedPaths);
//! // const findings = askChromapm(wantedFrames);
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
/// Import what one lifecycle asks for.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
/// Import the facts interface that prepares candidates.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// Import the event form of a pathname.
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::EventPath;
/// Import the lifecycle's candidates.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    ContentState,
    LifecycleContent,
};
/// Import the finding and outcome types of a check.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    PolicyFinding,
    PolicyOutcome,
};
/// Import the snapshot lookup shared with the second `--which` call and the frames.
use super::policy_catalog_specifiers_snapshot::{
    snapshot_candidates,
    snapshot_paths,
};
/// Import the directory this command started in.
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory;
/// Import the repository location's common directory and worktree top level.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::{
    common_directory,
    worktree_root,
};
/// Import the environment's one variable lookup.
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value;
/// Import where a short-lived tracked path list sits.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places_repository::prepare_repository_scratch_for_a_commit;
/// Import the unique scratch name.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// Import the program's scratch place names.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SCRATCH_PLACES;
/// Import the repair tool run with standard input.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command::run_tool_with_input;
/// Import the command,
/// its bounds and its ending.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_answers::{
    ToolCommand,
    ToolEnd,
    ToolLimits,
    ToolRun,
};
/// Import the same program lookup the toolchain repair uses.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::install::find_chromapm_for_folder;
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
/// Import the borrowed path type.
use std::path::{
    Path,
    PathBuf,
};
/// Import `HashMap` for snapshot candidates by path (sibling `BTreeMap` keeps keys sorted).
/// Why:
/// each wanted path finds its snapshot candidate once,
/// in any order.
use std::collections::HashMap;

/// The status chromapm's `--which` answers when it needs the all-tracked call.
const NEEDS_ALL_TRACKED_EXIT_CODE: i32 = 4;

/// Every finding kind chromapm's answer can carry.
const FINDING_CODES: &[&str] = &[
    "unsupported-manifest-format",
    "invalid-manifest",
    "malformed-section",
    "duplicate-key",
    "non-string-specifier",
    "disallowed-specifier",
    "missing-catalog-entry",
];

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

/// The outcome of skipping the check with one reason for the person.
fn not_checked(reason: String) -> PolicyOutcome {
    return PolicyOutcome::Skipped {
        message: format!("mono/catalog-specifiers was not checked: {reason}"),
        path: None,
    };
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
fn changed_paths_input(version: &CandidateVersion) -> Vec<u8> {
    let mut stream: Vec<u8> = Vec::new();
    for candidate in version.candidates() {
        stream.extend_from_slice(candidate.path.as_slice());
        stream.push(0);
    }
    return stream;
}

/// The paths chromapm named on standard output,
/// each ended by a NUL byte.
fn wanted_paths_from_answer(stdout: &[u8]) -> Result<Vec<Vec<u8>>, String> {
    if !stdout.is_empty() && stdout.last() != Some(&0) {
        return Err(String::from(
            "the wanted path list does not end with a NUL byte",
        ));
    }
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for part in stdout.split(|byte| return *byte == 0) {
        if !part.is_empty() {
            paths.push(part.to_vec());
        }
    }
    return Ok(paths);
}

/// The framed snapshot bytes of every wanted path,
/// with presence bytes.
fn frames_input(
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

/// The static code of one answer's kind word.
fn code_of(kind: &str) -> Option<&'static str> {
    for code in FINDING_CODES {
        if *code == kind {
            return Some(code);
        }
    }
    return None;
}

/// What:
///  Turn chromapm's JSON lines into the engine's findings.
/// Why:
///  A line that lacks a field the answer promises means the command answered another shape,
///  so the rule is not checked rather than read as clean or as a finding with invented text.
fn findings_from_answer(stdout: &[u8]) -> Result<Vec<PolicyFinding>, String> {
    let text: String = match String::from_utf8(stdout.to_vec()) {
        Ok(decoded) => decoded,
        Err(error) => return Err(format!("the answer is not UTF-8 text: {error}")),
    };
    let mut findings: Vec<PolicyFinding> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let value: serde_json::Value = match serde_json::from_str(line) {
            Ok(parsed) => parsed,
            Err(error) => return Err(format!("the answer holds a line that is not JSON: {error}")),
        };
        let kind: &str = match value.get("kind").and_then(serde_json::Value::as_str) {
            Some(found) => found,
            None => return Err(String::from("the answer holds a finding without a kind")),
        };
        let code: &'static str = match code_of(kind) {
            Some(found) => found,
            None => {
                return Err(format!(
                    "the answer holds a finding kind this release does not know: {kind}"
                ));
            }
        };
        let message: String = match value.get("message").and_then(serde_json::Value::as_str) {
            Some(found) => found.to_owned(),
            None => {
                return Err(String::from(
                    "the answer holds a finding without its message",
                ));
            }
        };
        let raw_path: &Vec<serde_json::Value> =
            match value.get("pathBytes").and_then(serde_json::Value::as_array) {
                Some(found) => found,
                None => {
                    return Err(String::from(
                        "the answer holds a finding without its path bytes",
                    ));
                }
            };
        let mut path: Vec<u8> = Vec::with_capacity(raw_path.len());
        for number in raw_path {
            let wide: u64 = match number.as_u64() {
                Some(found) => found,
                None => {
                    return Err(String::from(
                        "the answer holds a path byte that is not a number",
                    ));
                }
            };
            let byte: u8 = match u8::try_from(wide) {
                Ok(found) => found,
                Err(error) => {
                    return Err(format!(
                        "the answer holds a path byte out of range: {error}"
                    ));
                }
            };
            path.push(byte);
        }
        findings.push(PolicyFinding {
            code,
            message,
            path: Some(EventPath::from_git_bytes(path.as_slice())),
            location: None,
            fix_available: false,
            commit_correction: None,
        });
    }
    return Ok(findings);
}

/// The words for a run that did not answer.
fn run_failure(run: &ToolRun) -> Option<String> {
    if !run.notes.is_empty() {
        return Some(format!(
            "its output was cut short ({})",
            run.notes.join("; ")
        ));
    }
    return match &run.end {
        ToolEnd::Succeeded => None,
        ToolEnd::Failed(reason) => Some(reason.clone()),
        ToolEnd::TimedOut => Some(String::from(
            "chromapm showed no sign of work and was stopped",
        )),
        ToolEnd::CeilingReached(ceiling) => Some(format!(
            "chromapm was still running at its {ceiling:?} ceiling and was stopped"
        )),
    };
}

/// The failure outcome of a chromapm start that did not answer as asked.
fn failed_start(run: &ToolRun) -> PolicyOutcome {
    let reason: String =
        run_failure(run).unwrap_or_else(|| return String::from("it gave no answer"));
    return not_checked(format!(
        "asking chromapm catalog-specifiers failed: {reason}"
    ));
}

/// The command chromapm is given for `folder`,
/// with its extra arguments.
fn chromapm_command(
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
fn tool_limits() -> ToolLimits {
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
fn all_tracked_file(
    location: &crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation,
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

/// What:
///  Judge the lifecycle's candidates by asking chromapm's `catalog-specifiers` command.
///  `<F: RepositoryFacts>` accepts any facts provider;
///  `&mut ContentState` lends the shared candidates for reading;
///  `environment` is the invocation's variables and `start_directory` where it started.
/// Why:
///   The two calls give chromapm only paths and snapshot bytes,
///  so it names the files and meets no package manager file in this program.
///  The result is the command's own findings and words,
///  or a skipped check that lets the commit go on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function checkCatalogSpecifiers(content, lifecycle, facts, environment, start): Promise<PolicyOutcome>;
/// ```
pub(crate) fn check_catalog_specifiers<F: RepositoryFacts>(
    content: &mut ContentState,
    lifecycle: &LifecycleContent,
    facts: &mut F,
    environment: &[(OsString, OsString)],
    start_directory: &StartDirectory,
) -> PolicyOutcome {
    return match check_policy(content, lifecycle, facts, environment, start_directory) {
        Ok(findings) => PolicyOutcome::Findings(findings),
        Err(outcome) => outcome,
    };
}

/// The body of the check,
/// answering either findings or the outcome it ended as.
fn check_policy<F: RepositoryFacts>(
    content: &mut ContentState,
    lifecycle: &LifecycleContent,
    facts: &mut F,
    environment: &[(OsString, OsString)],
    start_directory: &StartDirectory,
) -> Result<Vec<PolicyFinding>, PolicyOutcome> {
    let Some(version) = content.version(lifecycle, facts)? else {
        return Ok(Vec::new());
    };
    if version.candidates().is_empty() {
        return Ok(Vec::new());
    }
    let unfinished: bool = matches!(
        lifecycle,
        LifecycleContent::Requested(CandidateRequest::Pushed(_) | CandidateRequest::Add(_))
    );
    let location = match facts.location() {
        Ok(found) => found,
        Err(reason) => {
            return Err(not_checked(format!(
                "the worktree root could not be read: {reason}"
            )));
        }
    };
    let Some(folder) = worktree_root(&location.identity) else {
        return Err(not_checked(String::from(
            "this command stands in no worktree to name as the folder",
        )));
    };
    let search_path: Option<OsString> = environment_value(environment, "PATH");
    let start_outcome: Result<PathBuf, String> = start_directory.clone().into_outcome();
    let Some(program) = find_chromapm_for_folder(folder, search_path.as_deref(), &start_outcome)
    else {
        return Err(not_checked(String::from(
            "chromapm was not found on the search path, in the worktree or in its launcher record",
        )));
    };
    let limits: ToolLimits = tool_limits();
    let changed: Vec<u8> = changed_paths_input(&version);
    let mut which_arguments: Vec<OsString> = vec![OsString::from("--which")];
    if unfinished {
        which_arguments.push(OsString::from("--unfinished"));
    }
    let first: ToolRun = run_tool_with_input(
        program.as_path(),
        &chromapm_command(folder, which_arguments, environment),
        limits,
        changed.clone(),
    );
    let wanted: Vec<Vec<u8>> = if first.exit_code == Some(NEEDS_ALL_TRACKED_EXIT_CODE)
        && first.notes.is_empty()
        && !unfinished
    {
        let paths: Vec<Vec<u8>> = snapshot_paths(content, lifecycle)?;
        let tracked: PathBuf = all_tracked_file(&location, paths.as_slice())?;
        let second_arguments: Vec<OsString> = vec![
            OsString::from("--which"),
            OsString::from("--all-tracked"),
            tracked.as_os_str().to_os_string(),
        ];
        let second: ToolRun = run_tool_with_input(
            program.as_path(),
            &chromapm_command(folder, second_arguments, environment),
            limits,
            changed,
        );
        let _ = std::fs::remove_file(tracked.as_path());
        if run_failure(&second).is_some() {
            return Err(failed_start(&second));
        }
        match wanted_paths_from_answer(second.stdout.as_slice()) {
            Ok(found) => found,
            Err(reason) => {
                return Err(not_checked(format!(
                    "chromapm catalog-specifiers answered: {reason}"
                )));
            }
        }
    } else {
        if run_failure(&first).is_some() {
            return Err(failed_start(&first));
        }
        match wanted_paths_from_answer(first.stdout.as_slice()) {
            Ok(found) => found,
            Err(reason) => {
                return Err(not_checked(format!(
                    "chromapm catalog-specifiers answered: {reason}"
                )));
            }
        }
    };
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    let frames: Vec<u8> = frames_input(content, lifecycle, &version, wanted.as_slice())?;
    let run: ToolRun = run_tool_with_input(
        program.as_path(),
        &chromapm_command(folder, Vec::new(), environment),
        limits,
        frames,
    );
    if run_failure(&run).is_some() {
        return Err(failed_start(&run));
    }
    return match findings_from_answer(run.stdout.as_slice()) {
        Ok(findings) => Ok(findings),
        Err(reason) => Err(not_checked(format!(
            "chromapm catalog-specifiers answered: {reason}"
        ))),
    };
}

/// Check controls over real candidates stay out of the release executable.
#[cfg(test)]
#[path = "policy_catalog_specifiers_tests.rs"]
mod tests;
