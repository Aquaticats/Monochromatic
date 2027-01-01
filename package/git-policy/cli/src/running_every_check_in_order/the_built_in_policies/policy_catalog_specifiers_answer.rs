//! What:
//!  The reading of chromapm's `catalog-specifiers` answer:
//!  the wanted paths it names,
//!  and the policy outcome when its run failed or the check is skipped.
//! Why:
//!  The rule and its wording belong to chromapm,
//!  so this policy reads chromapm's own path list and failure words,
//!  and turns a missing,
//!  old or failing chromapm into one skipped-check notice.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const wanted = wantedPathsFromAnswer(stdout);
//! // const skipped = notChecked('reason');
//! ```

/// Import the outcome type of a check.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
/// Import the command's ending.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_answers::ToolEnd;
/// Import the command's run result.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_answers::ToolRun;

/// The outcome of skipping the check with one reason for the person.
pub(super) fn not_checked(reason: String) -> PolicyOutcome {
    return PolicyOutcome::Skipped {
        message: format!("mono/catalog-specifiers was not checked: {reason}"),
        path: None,
    };
}

/// Whether one byte ends a NUL-separated path list.
fn is_nul_terminator(byte: &u8) -> bool {
    return *byte == 0;
}

/// The paths chromapm named on standard output,
/// each ended by a NUL byte.
pub(super) fn wanted_paths_from_answer(stdout: &[u8]) -> Result<Vec<Vec<u8>>, String> {
    if !stdout.is_empty() && stdout.last() != Some(&0) {
        return Err(String::from(
            "the wanted path list does not end with a NUL byte",
        ));
    }
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for part in stdout.split(is_nul_terminator) {
        if !part.is_empty() {
            paths.push(part.to_vec());
        }
    }
    return Ok(paths);
}

/// The words for a run that did not answer.
pub(super) fn run_failure(run: &ToolRun) -> Option<String> {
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

/// The reason a run that ended with no failure word gives.
fn no_answer_reason() -> String {
    return String::from("it gave no answer");
}

/// The failure outcome of a chromapm start that did not answer as asked.
pub(super) fn failed_start(run: &ToolRun) -> PolicyOutcome {
    let reason: String = run_failure(run).unwrap_or_else(no_answer_reason);
    return not_checked(format!(
        "asking chromapm catalog-specifiers failed: {reason}"
    ));
}
