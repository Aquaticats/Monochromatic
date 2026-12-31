//! What:
//!  The optional `mono/catalog-specifiers` policy:
//!  every dependency in a tracked `package.json` is `catalog:`,
//! `catalog:<name>` or exactly `workspace:*`,
//!  and no `package.json5`,
//! `package.yaml` or `package.yml` is tracked.
//! Why:
//!  The rule and its wording belong to chromapm's `catalog-specifiers` command,
//!  so this policy hands that command the snapshot's bytes on standard input,
//!  never the worktree's,
//!  and turns its JSON lines into the engine's findings.
//!  A commit of files the rule does not judge starts no program.
//!  When chromapm is absent,
//!  too old to know the command or answers an error,
//!  the commit goes on and one line says the rule was not checked and why.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const findings = askChromapm(snapshot); // no start when no judged file changed
//! ```

/// Import the candidate's mode.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
/// Import the candidate change kinds.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_diff_records::CandidateChange;
/// Import the candidate type.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_candidate_version::Candidate;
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
/// Import the snapshot lookup shared with the workspace-catalog checks.
use super::policy_catalog_specifiers_snapshot::{
    WORKSPACE_FILE_NAME,
    file_name,
    load_workspace_bytes,
    snapshot_candidates,
};
/// Import the directory this command started in.
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory;
/// Import the worktree top level from a repository location.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::worktree_root;
/// Import the environment's one variable lookup.
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value;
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
/// Import `OsString` and its byte form.
use std::ffi::OsString;
/// Import `OsStringExt` for a manifest path's exact bytes.
use std::os::unix::ffi::OsStringExt;
/// Import the reference-counted byte buffer.
use std::rc::Rc;

/// The one file name whose bytes the rule reads.
pub const MANIFEST_FILE_NAME: &[u8] = b"package.json";

/// The three manifest names the rule refuses by name alone.
const UNSUPPORTED_FILE_NAMES: &[&[u8]] = &[b"package.json5", b"package.yaml", b"package.yml"];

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
///  Whether the rule looks at a candidate.
/// Why:
///   Deletions have no content and cannot add a literal version.
///  A submodule entry has no blob here and is no manifest.
///  A symbolic link is looked at:
/// its blob is the link target,
///  which the rule reports as an unreadable manifest,
/// so a link cannot hide a manifest from the policy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const looked = candidate.change !== 'deleted' && candidate.mode !== 'gitlink';
/// ```
fn is_looked_at(candidate: &Candidate) -> bool {
    if candidate.change == CandidateChange::Deleted {
        return false;
    }
    return candidate.mode != CandidateMode::Gitlink;
}

/// Whether a file name is one the rule judges by name alone.
fn is_unsupported_name(name: &[u8]) -> bool {
    return UNSUPPORTED_FILE_NAMES.contains(&name);
}

/// What:
///  One path the command is asked to judge,
///  and the candidate whose snapshot bytes it reads,
///  or none for a name judged without its bytes.
/// Why:
///  The frame asks for one byte blob per path,
///  and the rule never reads a manifest it refuses by name.
struct CheckedPath {
    /// The repository-relative path as Git holds it.
    path: Vec<u8>,
    /// The snapshot candidate whose bytes follow,
    /// or none for an empty frame.
    candidate: Option<Candidate>,
}

/// The outcome of skipping the check with one reason for the person.
fn not_checked(reason: String) -> PolicyOutcome {
    return PolicyOutcome::Skipped {
        message: format!("mono/catalog-specifiers was not checked: {reason}"),
        path: None,
    };
}

/// Frame one byte blob as an eight-byte big-endian length and its bytes.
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

/// The command's input frames:
/// the workspace presence byte and bytes,
/// then one blob for each manifest path in argument order.
fn framed_input(
    workspace: Option<&Rc<[u8]>>,
    files: &[(Vec<u8>, Vec<u8>)],
) -> Result<Vec<u8>, String> {
    let mut stream: Vec<u8> = Vec::new();
    match workspace {
        None => stream.push(0),
        Some(bytes) => {
            stream.push(1);
            push_blob(&mut stream, bytes.as_ref())?;
        }
    }
    for (_, bytes) in files {
        push_blob(&mut stream, bytes.as_slice())?;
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
            None => return Err(format!("the answer holds a finding kind this release does not know: {kind}")),
        };
        let message: String = match value.get("message").and_then(serde_json::Value::as_str) {
            Some(found) => found.to_owned(),
            None => return Err(String::from("the answer holds a finding without its message")),
        };
        let raw_path: &Vec<serde_json::Value> =
            match value.get("pathBytes").and_then(serde_json::Value::as_array) {
                Some(found) => found,
                None => return Err(String::from("the answer holds a finding without its path bytes")),
            };
        let mut path: Vec<u8> = Vec::with_capacity(raw_path.len());
        for number in raw_path {
            let byte: u64 = match number.as_u64() {
                Some(found) => found,
                None => return Err(String::from("the answer holds a path byte that is not a number")),
            };
            let byte: u8 = match u8::try_from(byte) {
                Ok(found) => found,
                Err(error) => return Err(format!("the answer holds a path byte out of range: {error}")),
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
        return Some(format!("its output was cut short ({})", run.notes.join("; ")));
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

/// What:
///  Judge the lifecycle's candidates by asking chromapm's `catalog-specifiers` command.
///  `<F: RepositoryFacts>` accepts any facts provider;
///  `&mut ContentState` lends the shared candidates for reading;
///  `environment` is the invocation's variables and `start_directory` where it started.
/// Why:
///   Only a changed file the rule judges starts the command,
///  and a commit of ordinary files starts nothing.
///  A manifest is read through the candidate bytes of its snapshot,
///  never the worktree's copy.
///  The workspace file is supplied from the same snapshot,
///  and its change makes every tracked manifest of that snapshot judged.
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
    let judges_spelling_only: bool = matches!(
        lifecycle,
        LifecycleContent::Requested(CandidateRequest::Pushed(_) | CandidateRequest::Add(_))
    );
    let workspace_changed: bool = matches!(
        version.candidate_at_path(WORKSPACE_FILE_NAME),
        Some(candidate) if candidate.change != CandidateChange::Deleted
    );
    let mut has_manifest_candidate: bool = false;
    let mut judged_changed: bool = !judges_spelling_only && workspace_changed;
    for candidate in version.candidates() {
        if !is_looked_at(candidate) {
            continue;
        }
        let name: &[u8] = file_name(candidate.path.as_slice());
        if name == MANIFEST_FILE_NAME {
            has_manifest_candidate = true;
            judged_changed = true;
        } else if is_unsupported_name(name) {
            judged_changed = true;
        }
    }
    if !judged_changed {
        return Ok(Vec::new());
    }
    let files: Vec<CheckedPath> = if !judges_spelling_only && workspace_changed {
        let mut files: Vec<CheckedPath> = Vec::new();
        for candidate in version.candidates() {
            if is_looked_at(candidate)
                && is_unsupported_name(file_name(candidate.path.as_slice()))
            {
                files.push(CheckedPath {
                    path: candidate.path.clone(),
                    candidate: None,
                });
            }
        }
        for candidate in snapshot_candidates(content, lifecycle, None, true)? {
            files.push(CheckedPath {
                path: candidate.path.clone(),
                candidate: Some(candidate),
            });
        }
        files
    } else {
        let mut files: Vec<CheckedPath> = Vec::new();
        for candidate in version.candidates() {
            if !is_looked_at(candidate) {
                continue;
            }
            let name: &[u8] = file_name(candidate.path.as_slice());
            if name == MANIFEST_FILE_NAME {
                files.push(CheckedPath {
                    path: candidate.path.clone(),
                    candidate: Some(candidate.clone()),
                });
            } else if is_unsupported_name(name) {
                files.push(CheckedPath {
                    path: candidate.path.clone(),
                    candidate: None,
                });
            }
        }
        files
    };
    let workspace: Option<Rc<[u8]>> = if !judges_spelling_only
        && (workspace_changed || has_manifest_candidate)
    {
        load_workspace_bytes(content, lifecycle, &version)?
    } else {
        None
    };
    let mut framed_files: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    for checked in files {
        let bytes: Vec<u8> = match checked.candidate {
            Some(candidate) => content.bytes(&candidate)?.to_vec(),
            None => Vec::new(),
        };
        framed_files.push((checked.path, bytes));
    }
    let input: Vec<u8> = match framed_input(workspace.as_ref(), framed_files.as_slice()) {
        Ok(built) => built,
        Err(reason) => return Err(not_checked(reason)),
    };
    let location = match facts.location() {
        Ok(found) => found,
        Err(reason) => return Err(not_checked(format!("the worktree root could not be read: {reason}"))),
    };
    let Some(folder) = worktree_root(&location.identity) else {
        return Err(not_checked(String::from(
            "this command stands in no worktree to name as the folder",
        )));
    };
    let search_path: Option<OsString> = environment_value(environment, "PATH");
    let start_outcome: Result<std::path::PathBuf, String> = start_directory.clone().into_outcome();
    let Some(program) = find_chromapm_for_folder(
        folder,
        search_path.as_deref(),
        &start_outcome,
    ) else {
        return Err(not_checked(String::from(
            "chromapm was not found on the search path, in the worktree or in its launcher record",
        )));
    };
    let mut arguments: Vec<OsString> = vec![
        OsString::from("catalog-specifiers"),
        OsString::from("--folder"),
        folder.as_os_str().to_os_string(),
    ];
    for (path, _) in &framed_files {
        arguments.push(OsString::from_vec(path.clone()));
    }
    let mut set: Vec<(OsString, OsString)> = Vec::new();
    if let Some(path) = environment_value(environment, "PATH") {
        set.push((OsString::from("PATH"), path));
    }
    let command: ToolCommand = ToolCommand {
        arguments,
        directory: folder.to_path_buf(),
        set,
    };
    let limits: ToolLimits = ToolLimits {
        window: TOOL_QUIET_WINDOW,
        connected_window: CONNECTED_PUSH_QUIET_WINDOW,
        ceiling: REPAIR_TOOL_CEILING,
        notice_after: REPAIR_TOOL_NOTICE_AFTER,
        start: REPAIR_TOOL_START_CEILING,
        notice_write_ceiling: REPAIR_NOTICE_WRITE_CEILING,
    };
    let run: ToolRun = run_tool_with_input(program.as_path(), &command, limits, input);
    if let Some(reason) = run_failure(&run) {
        return Err(not_checked(format!("asking chromapm catalog-specifiers failed: {reason}")));
    }
    return match findings_from_answer(run.stdout.as_slice()) {
        Ok(findings) => Ok(findings),
        Err(reason) => Err(not_checked(format!("chromapm catalog-specifiers answered: {reason}"))),
    };
}

/// Check controls over real candidates stay out of the release executable.
#[cfg(test)]
#[path = "policy_catalog_specifiers_tests.rs"]
mod tests;
