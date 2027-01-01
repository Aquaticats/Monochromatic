//! What:
//!  The optional `mono/catalog-specifiers` policy,
//!  which asks chromapm's `catalog-specifiers` command in its two calls:
//! `--which` names the files chromapm wants,
//!  and the plain call judges their framed snapshot bytes and prints findings.
//!  The questions to chromapm stand in `policy_catalog_specifiers_question.rs`,
//!  the reading of its answer in `policy_catalog_specifiers_answer.rs`,
//!  and its findings in `policy_catalog_specifiers_findings.rs`.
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

/// Import what one lifecycle asks for.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
/// Import the facts interface that prepares candidates.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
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
/// Import the snapshot path list shared with the second `--which` call.
use super::policy_catalog_specifiers_snapshot::snapshot_paths;
/// Import the reading of chromapm's answer.
use super::policy_catalog_specifiers_answer::{
    failed_start,
    not_checked,
    run_failure,
    wanted_paths_from_answer,
};
/// Import the reading of chromapm's findings.
use super::policy_catalog_specifiers_findings::findings_from_answer;
/// Import the questions this policy asks chromapm.
use super::policy_catalog_specifiers_question::{
    all_tracked_file,
    changed_paths_input,
    chromapm_command,
    frames_input,
    tool_limits,
};
/// Import the directory this command started in.
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory;
/// Import the repository location's worktree top level.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::worktree_root;
/// Import the environment's one variable lookup.
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value;
/// Import the repair tool run with standard input.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command::run_tool_with_input;
/// Import the command's bounds and run result.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_answers::{
    ToolLimits,
    ToolRun,
};
/// Import the same program lookup the toolchain repair uses.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::install::find_chromapm_for_folder;
/// Import `OsString` for raw argument and path bytes.
use std::ffi::OsString;
/// Import the owned path type.
use std::path::PathBuf;

/// The status chromapm's `--which` answers when it needs the all-tracked call.
const NEEDS_ALL_TRACKED_EXIT_CODE: i32 = 4;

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
