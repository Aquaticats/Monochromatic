//! What:
//! pushing the checkout and building the probe handler in the guest.
//! Why:
//! the build is detached and its refusal carries the log's tail;
//! a missing host copy reports the wait refusal and its diagnostic line.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_start_probe_fixture::{
    BUILD_FINISH_MARGIN_MILLISECONDS,
    BUILD_LOG,
    CRATE_BUILD_TIMEOUT_MILLISECONDS,
    GuestBuildEnd,
    guest_build_end_of,
};
use crate::check_guest_start_probe_scripts_build::crate_build_script;
use git_policy_cli_container_tests::guest_execution_guest_cli_completion::complete_detached_with_runner;
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;
use git_policy_cli_container_tests::guest_execution_host_command::push_worktree_snapshot;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::{
    run_quiet_step_command,
    run_required_step_command,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_detached_start::start_detached_guest_script;
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
use std::cell::RefCell;
use std::io::ErrorKind;
use std::path::Path;

/// Where one driver reports diagnostic lines that TypeScript wrote to stderr.
pub trait StartProbeDiagnostics {
    /// Report one diagnostic line.
    fn report_line(
        &mut self,
        line: &str,
    );
}

/// The production diagnostic sink that prints to standard error.
pub struct TerminalStartProbeDiagnostics;

impl StartProbeDiagnostics for TerminalStartProbeDiagnostics {
    /// Print one line to standard error.
    fn report_line(
        &mut self,
        line: &str,
    ) {
        eprintln!("{line}");
    }
}

/// Format one operating-system read error with Node's message shape.
fn node_read_error(
    path: &str,
    error: std::io::Error,
) -> String {
    return match error.kind() {
        ErrorKind::NotFound => format!("ENOENT: no such file or directory, open '{path}'"),
        ErrorKind::PermissionDenied => format!("EACCES: permission denied, open '{path}'"),
        ErrorKind::IsADirectory => String::from("EISDIR: illegal operation on a directory, read"),
        _ => error.to_string(),
    };
}

/// Read one host log copy with Node-compatible missing-file wording.
fn read_host_copy(path: &str) -> Result<String, String> {
    return match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(error) => Err(node_read_error(path, error)),
    };
}

/// The refusal a failed build wait earns,
/// read from the pulled host copy.
fn refusal_from_the_log(
    text: &str,
    caught: GuestScriptRefusal,
) -> GuestScriptRefusal {
    return match guest_build_end_of(text) {
        GuestBuildEnd::Ended => caught,
        GuestBuildEnd::Failed {
            status,
            tail,
        } => GuestScriptRefusal::guest_driver(format!(
            "{BUILD_LOG}: the guest build ended {status}; the last {} line(s) of its own log are:\n{}",
            tail.len(),
            tail.join("\n")
        )),
    };
}

/// Read the host copy back after a wait refusal and answer the refusal to throw.
fn refusal_after_the_wait<Diagnostics: StartProbeDiagnostics>(
    chosen: &GuestChosen,
    caught: GuestScriptRefusal,
    diagnostics: &mut Diagnostics,
) -> GuestScriptRefusal {
    let path: String = join_posix(&[chosen.log_dir.clone(), BUILD_LOG.to_owned()]);
    return match read_host_copy(path.as_str()) {
        Ok(text) => refusal_from_the_log(text.as_str(), caught),
        Err(unreadable) => {
            diagnostics.report_line(format!(
                "{BUILD_LOG}: the host copy could not be read back after the wait refused: {unreadable}"
            ).as_str());
            caught
        }
    };
}

/// Start the detached crate build script through the shared launcher helpers.
fn start_detached_build<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    script: &str,
) -> Result<(), GuestScriptRefusal> {
    let cell: RefCell<&mut Runner> = RefCell::new(runner);
    let mut ensure = |guest: &GuestChosen, _words: &_| {
        let mut guard = cell.borrow_mut();
        let runner_ref: &mut Runner = &mut **guard;
        return ensure_guest_shared_folder(
            runner_ref,
            prepared,
            &target.backend,
            guest,
        );
    };
    let mut run_required = |request: &GuestStepCommandRequest| {
        let mut guard = cell.borrow_mut();
        let runner_ref: &mut Runner = &mut **guard;
        return run_required_step_command(runner_ref, request);
    };
    let mut run_quiet = |request: &GuestQuietCommandRequest| {
        let mut guard = cell.borrow_mut();
        let runner_ref: &mut Runner = &mut **guard;
        return run_quiet_step_command(runner_ref, request);
    };
    return start_detached_guest_script(
        chosen,
        script,
        BUILD_LOG,
        CRATE_BUILD_TIMEOUT_MILLISECONDS,
        GuestNameCheck::Launcher,
        &target.words,
        &mut ensure,
        &mut run_required,
        &mut run_quiet,
    );
}

/// Push the checkout snapshot and build the probe handler in the guest.
pub fn build_in_guest<Runner: ProgramRunner, Diagnostics: StartProbeDiagnostics>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    package_root: &Path,
    diagnostics: &mut Diagnostics,
) -> Result<(), GuestScriptRefusal> {
    let facts: GuestFacts = GuestFacts {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
    push_worktree_snapshot(runner, &target.backend, &facts, package_root)?;
    let script: String = crate_build_script();
    start_detached_build(runner, prepared, target, chosen, script.as_str())?;
    let finish_timeout: i64 =
        CRATE_BUILD_TIMEOUT_MILLISECONDS + BUILD_FINISH_MARGIN_MILLISECONDS;
    return match complete_detached_with_runner(
        runner,
        &target.words,
        chosen,
        BUILD_LOG,
        finish_timeout,
    ) {
        Ok(_pulled) => Ok(()),
        Err(caught) => Err(refusal_after_the_wait(chosen, caught, diagnostics)),
    };
}
