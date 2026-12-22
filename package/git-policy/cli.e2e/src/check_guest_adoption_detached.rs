//! What:
//!  The concrete adopted-guest bindings over the shared guest operations:
//!  one guest script,
//!  one detached step,
//!  and one pulled log.
//! Why:
//!  The adoption arms and other guest drivers share this detached-step wiring
//!  without repeating the shared start,
//!  wait,
//!  push and pull rules.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use git_policy_cli_container_tests::guest_execution_guest_cli_completion::complete_detached_with_runner;
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::{
    ensure_guest_shared_folder,
    run_guest_script,
};
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::{
    run_quiet_step_command,
    run_required_step_command,
};
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_detached_log_files::pull_guest_log;
use git_policy_cli_container_tests::guest_script_detached_start::start_detached_guest_script;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
use std::cell::RefCell;

/// Run one guest script through `mvm exec` and answer its host log.
pub fn guest_script<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
) -> Result<String, GuestScriptRefusal> {
    return run_guest_script(
        runner,
        &target.backend,
        chosen,
        script,
        log,
        timeout_milliseconds,
    );
}

/// Pull one guest log through `mvm pull`,
/// probing absence the shared way.
pub fn pull_log<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    file: &str,
    log: &str,
) -> Result<String, GuestScriptRefusal> {
    let cell: RefCell<&mut Runner> = RefCell::new(runner);
    let mut run_step = |request: &GuestStepCommandRequest| {
        let mut guard = cell.borrow_mut();
        let runner_ref: &mut Runner = &mut **guard;
        return runner_ref.run_step(request);
    };
    let mut run_quiet = |request: &GuestQuietCommandRequest| {
        let mut guard = cell.borrow_mut();
        let runner_ref: &mut Runner = &mut **guard;
        return runner_ref.run_quiet(request);
    };
    return pull_guest_log(
        chosen,
        file,
        log,
        &target.words,
        &mut run_step,
        &mut run_quiet,
    );
}

/// Start one detached guest script,
/// wait for its status line and pull its log.
pub fn detached_step<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
    finish_timeout_milliseconds: i64,
) -> Result<String, GuestScriptRefusal> {
    {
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
        start_detached_guest_script(
            chosen,
            script,
            log,
            timeout_milliseconds,
            GuestNameCheck::Launcher,
            &target.words,
            &mut ensure,
            &mut run_required,
            &mut run_quiet,
        )?;
    }
    return complete_detached_with_runner(
        runner,
        &target.words,
        chosen,
        log,
        finish_timeout_milliseconds,
    );
}
