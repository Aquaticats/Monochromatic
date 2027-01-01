//! What:
//!  Hand a new worktree to chromapm once,
//!  from the commit service.
//! Why:
//!  chromapm's one install replaces the wrapper's own relink,
//!  and a missing,
//!  old or failing program leaves one notice in the worktree and settles the record once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const verdict = await installNewWorktreeWithChromapm(item, entry, source, environment);
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_notice::{
    notice_target_of_a_worktree,
    record_notice,
    the_unrepaired_package_state_line,
};
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkEntry;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PLUMBING_STEP_CEILING;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::{
    PATH_VARIABLE,
    RepairEnvironment,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::install::find_chromapm_for_folder;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_a_job_or_in_turn;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::process::{
    Command,
    Output,
    Stdio,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "packageRepairRelinkJob";

/// The program,
/// folder,
/// source folder,
/// start directory and search path one chromapm install call carries.
type ChromapmInstallAsk = (
    std::path::PathBuf,
    std::path::PathBuf,
    std::path::PathBuf,
    Result<std::path::PathBuf, String>,
    Option<std::ffi::OsString>,
);

/// What:
///  Record the one notice in the worktree's own Git directory,
///  or where the record was drained from when that directory cannot be proved.
/// Why:
///  A notice outside the worktree would never be shown to a command there.
fn tell_the_new_worktree(
    item: &WorkItem,
    root: &std::path::Path,
    line: &str,
) {
    let target: std::path::PathBuf =
        match notice_target_of_a_worktree(item.git_dir.as_path(), root, item.created.as_str()) {
            Some(found) => found,
            None => item.git_dir.clone(),
        };
    if let Err(problem) = record_notice(target.as_path(), item.id().as_str(), line) {
        debug(
            TAG,
            format!(
                "the notice for the package state of {} could not be written ({problem})",
                root.display()
            )
            .as_str(),
        );
    }
}

/// What:
///  The first words of a failed chromapm,
///  on one line.
/// Why:
///  The notice and the service's record each hold one complete line.
fn chromapm_failure_words(output: &Output) -> String {
    let errors: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let text: String = if errors.trim().is_empty() {
        String::from_utf8_lossy(output.stdout.as_slice()).into_owned()
    } else {
        errors
    };
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() {
        return String::from("no reason printed");
    }
    return words.join(" ");
}

/// What:
///  Whether chromapm's words name an option it does not know.
/// Why:
///  An old chromapm answers an unknown option with clap's
///  `error: unexpected argument '--...' found` and status 2
///  (measured with chromapm 0.3.0-alpha.19 on 2026-12-31);
///  a plan chromapm refuses also ends with status 2 but says
///  `$.<field> is not a known field` or `has no chromapm.plan.jsonc`,
///  which must not be reported as an old version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesAnUnknownOption = (output: Output) => chromapmFailureWords(output).includes("unexpected argument '--");
/// ```
fn names_an_unknown_option(output: &Output) -> bool {
    return chromapm_failure_words(output).contains("unexpected argument '--");
}

/// What:
///  Run chromapm's one install in the background and answer what it printed.
/// Why:
///  The start is bounded and off the runtime's tasks,
///  as every tool of the service is.
fn run_chromapm_install(
    (program, root, source, start_directory, search_path): ChromapmInstallAsk
) -> Result<Output, String> {
    let mut command: Command = Command::new(program.as_path());
    command
        .arg("install")
        .arg("--frozen-lockfile")
        .arg("--folder")
        .arg(root.as_path())
        .arg("--same-allowance-as")
        .arg(source.as_path())
        .arg("--background")
        .stdin(Stdio::null());
    if let Ok(directory) = start_directory {
        command.current_dir(directory.as_path());
    }
    match search_path {
        Some(path) => {
            command.env(PATH_VARIABLE, path);
        }
        None => {
            command.env_remove(PATH_VARIABLE);
        }
    }
    return match output_of_within_bound(&mut command, PLUMBING_STEP_CEILING) {
        Ok(output) => Ok(output),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Err(String::from("chromapm was not found"))
        }
        Err(error) => Err(format!(
            "chromapm install --frozen-lockfile --folder {} --background could not be run ({error})",
            root.display()
        )),
    };
}

/// What:
///  Hand a new worktree to chromapm once,
///  telling the worktree once if the program is missing,
///  too old or fails.
/// Why:
///  One call replaces the wrapper's own relink;
///  a failure is settled at once and never tried again.
pub(super) async fn install_new_worktree_with_chromapm(
    item: &WorkItem,
    entry: &RelinkEntry,
    source: &std::path::Path,
    environment: &RepairEnvironment,
) -> Verdict {
    let Some(program): Option<std::path::PathBuf> = find_chromapm_for_folder(
        entry.root.as_path(),
        environment.search_path.as_deref(),
        &environment.start_directory,
    ) else {
        return fail_the_install(item, entry, String::from("chromapm was not found"));
    };
    let state: ChromapmInstallAsk = (
        program,
        entry.root.clone(),
        source.to_path_buf(),
        environment.start_directory.clone(),
        environment.search_path.clone(),
    );
    let output: Output = match run_a_job_or_in_turn(state, run_chromapm_install).await {
        Ok(Ok(output)) => output,
        Ok(Err(reason)) => return fail_the_install(item, entry, reason),
        Err(refusal) => {
            return fail_the_install(
                item,
                entry,
                format!("chromapm could not be started ({refusal})"),
            );
        }
    };
    if output.status.success() {
        return Verdict::Done;
    }
    let words: String = chromapm_failure_words(&output);
    if output.status.code() == Some(2) && names_an_unknown_option(&output) {
        return fail_the_install(
            item,
            entry,
            format!(
                "chromapm is too old to answer install --background ({words}); update chromapm and run the command again"
            ),
        );
    }
    let status: String = match output.status.code() {
        Some(code) => code.to_string(),
        None => String::from("signal"),
    };
    return fail_the_install(
        item,
        entry,
        format!(
            "chromapm install --frozen-lockfile --folder {} --background failed ({status}): {words}",
            entry.root.display()
        ),
    );
}

/// What:
///  The verdict and the one notice of an install chromapm could not make right.
/// Why:
///  The record fails once and the worktree reads one line naming the reason and the command to run.
fn fail_the_install(
    item: &WorkItem,
    entry: &RelinkEntry,
    reason: String,
) -> Verdict {
    let line: String = the_unrepaired_package_state_line(entry.root.as_path(), reason.as_str());
    tell_the_new_worktree(item, entry.root.as_path(), line.as_str());
    return Verdict::Failed(line);
}
