//! What:
//!  The concrete adopted-guest bindings over the shared guest operations:
//!  one guest script,
//!  one detached step,
//!  and one pulled log.
//! Why:
//!  The adoption arms and other guest drivers share this detached-step wiring without repeating the shared start,
//!  wait,
//!  push and pull rules.

/// Import the resolved adoption guest target.
///
/// What:
///     `AdoptionGuestTarget` pairs the backend record with the script words resolved for it;
///     its sibling a bare `GuestBackend` lacks the words the detached step hands to the shared helpers.
/// Why:
///     each helper here passes the target's backend and words to the shared guest operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AdoptionGuestTarget } from './check-guest-adoption-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// Import the waiter that reads a detached script's last status line.
///
/// What:
///     `complete_detached_with_runner` waits for a detached script through the injected runner
///     and reads its completion status from its hosted status line;
///     its sibling polling the guest by hand would repeat the shared waiting rules.
/// Why:
///     the detached step hands its wait and status reading to this shared helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { completeDetachedWithRunner } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_completion::complete_detached_with_runner;
/// Import the shared guests' folder maker and its one-shot script runner.
///
/// What:
///     `ensure_guest_shared_folder` makes the guest's shared folder once through `PreparedGuests`,
///     and `run_guest_script` runs one script through `mvm exec` and answers its host log;
///     their sibling writing the folder command here would repeat the shared rules.
/// Why:
///     `guest_script` wraps `run_guest_script` and the detached step wraps the folder maker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ensureGuestSharedFolder, runGuestScript } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::{
    ensure_guest_shared_folder,
    run_guest_script,
};
/// Import the injectable process boundary the guest commands run through.
///
/// What:
///     `ProgramRunner` is the trait whose real implementation starts host processes and whose fake records them;
///     its sibling calling the operating system directly would make these bindings untestable without a guest.
/// Why:
///     the three bindings take a runner and hand it to the shared guest operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the visible,
/// required and quiet step command wrappers.
///
/// What:
///     `run_quiet_step_command` runs one step command whose output is kept off the terminal,
///     and `run_required_step_command` runs one that must succeed and keeps its output on failure;
///     their sibling `run_step_command` logs every call visibly.
/// Why:
///     the shared start,
///     ensure and pull helpers call back into these wrappers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runQuietStepCommand, runRequiredStepCommand } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::{
    run_quiet_step_command,
    run_required_step_command,
};
/// Import the record of the guest name and log folder this run chose.
///
/// What:
///     `GuestChosen` holds the guest's name and the folder its host logs go in;
///     its sibling passing the two strings separately would let them drift apart.
/// Why:
///     each binding takes the chosen guest and hands it to the shared guest helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the shared helper that pulls one guest log and reads its host copy.
///
/// What:
///     `pull_guest_log` runs the `mvm pull` step and reads the pulled file;
///     its sibling running `mvm pull` here would repeat the hold probe and step logging.
/// Why:
///     `pull_log` binds the shared puller to this package's runner and target words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pullGuestLog } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_detached_log_files::pull_guest_log;
/// Import the shared starter of one detached guest script.
///
/// What:
///     `start_detached_guest_script` writes the script into the guest's shared folder and starts it detached;
///     its sibling waiting for the script here would hold the host command open.
/// Why:
///     `detached_step` hands the shared starter the runner callbacks it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startDetachedGuestScript } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_detached_start::start_detached_guest_script;
/// Import the refusal types these bindings answer from the shared helpers.
///
/// What:
///     `GuestScriptRefusal` carries the refusal's class name and its sentence;
///     its sibling a bare `String` would lose the class name captured refusals compare.
/// Why:
///     all three bindings pass the shared helpers' refusals straight through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the choice of which guest script name check the starter runs.
///
/// What:
///     `GuestNameCheck` names the check the starter runs on the guest's script name (`None`,
///     `Launcher`);
///     its sibling a boolean flag would not name which check is chosen.
/// Why:
///     the detached step uses the `Launcher` check while the bindings around it do not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestNameCheck } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
/// Import the shared-folder preparation state the detached step hands on.
///
/// What:
///     `PreparedGuests` records which guests already have a shared folder so it is made once;
///     its sibling passing a fresh value each step would re-create the folder.
/// Why:
///     the detached step makes the guest's shared folder only once through this state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedGuests } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the request records the sharing step commands take.
///
/// What:
///     `GuestQuietCommandRequest` holds one command's program,
///     argument words and timeout for a quiet run,
///     and `GuestStepCommandRequest` the same for a logged required run;
///     their sibling loose arguments would lose the logged step record.
/// Why:
///     the closures handed to `pull_guest_log` and `start_detached_guest_script` receive these request
///     records,
///     so both request types are named here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestQuietCommandRequest, GuestStepCommandRequest } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
/// Import the interior-mutability cell that lets three closures share one runner.
///
/// What:
///     `RefCell` is Rust's checked borrowed-value holder whose borrow is resolved at run time instead of compile time;
///     its sibling `&mut Runner` would refuse a second borrow while the first closure still holds it.
/// Why:
///     the shared helpers call back several times with one runner borrowed through this cell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let runner: Runner = ...; // one mutable binding the callbacks close over
/// ```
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
