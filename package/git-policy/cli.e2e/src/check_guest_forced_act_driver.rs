//! The forced-act guest driver's guest-step operations.
//!
//! What:
//!  Runs the recipe step,
//!  the arm,
//!  the release phases,
//!  the pushed archive and
//!  the measurement or stops-report step with the shared guest helpers.
//! Why:
//!  These operations preserve the TypeScript command order,
//!  markers,
//!  logs and error sentences.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await recipe({ chosen, step, extraArgumentWords });
//! await runTheArm(chosen);
//! ```

use crate::check_guest_forced_act_arm_scripts::arm_script;
use crate::check_guest_forced_act_arm_scripts::release_arm_script;
use crate::check_guest_forced_act_constants::ARM_SHARED_LOG;
use crate::check_guest_forced_act_constants::ARM_TIMEOUT_MS;
use crate::check_guest_forced_act_constants::EXPECTED_MARKERS;
use crate::check_guest_forced_act_constants::FINISH_MARGIN_MS;
use crate::check_guest_forced_act_constants::RELEASE_MARKERS;
use crate::check_guest_forced_act_constants::RELEASE_SHARED_LOG;
use crate::check_guest_forced_act_error::CheckGuestForcedActError;
use crate::check_guest_forced_act_execution::backend_words_of;
use crate::check_guest_forced_act_execution::chosen_of;
use crate::check_guest_forced_act_execution::facts_of;
use crate::check_guest_forced_act_execution::pull_log_with_runner;
use crate::check_guest_forced_act_execution::require_log_markers;
use crate::check_guest_forced_act_execution::run_guest_script_with_words;
use crate::check_guest_forced_act_libtest_binary::push_the_libtest_binary;
use git_policy_cli_container_tests::guest_execution_guest_cli_completion::complete_detached_with_runner;
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;
use git_policy_cli_container_tests::guest_execution_host_command::recipe;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::{
    run_quiet_step_command,
    run_required_step_command,
};
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
use git_policy_cli_container_tests::guest_script_arm_log::holds_line_starting_with;
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_detached_start::start_detached_guest_script;
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
use std::cell::RefCell;

/// The extra recipe words a run's `--image` and `--kernel-release` name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recipeExtraArguments();
/// ```
pub fn recipe_extra_arguments(
    image: &str,
    kernel_release: &str,
) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    if !image.is_empty() {
        words.push(String::from("--image"));
        words.push(image.to_owned());
    }
    if !kernel_release.is_empty() {
        words.push(String::from("--kernel-release"));
        words.push(kernel_release.to_owned());
    }
    return words;
}

/// Run one recipe step with the run's extra flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recipe({ chosen, step, extraArgumentWords: recipeExtraArguments() });
/// ```
pub fn run_recipe_step<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    options: &GuestDriverOptions,
    step: &str,
    extra_arguments: &[String],
) -> Result<(), CheckGuestForcedActError> {
    let facts = facts_of(options);
    recipe(runner, &facts, step, extra_arguments, backend)?;
    return Ok(());
}

/// Remove one old shared guest log before a detached script starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await guest({ chosen, script: `rm --force /mnt/shared/${log}`, log: 'guest-remove-the-old-log.log', timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS });
/// ```
fn remove_old_shared_log<Runner: ProgramRunner>(
    runner: &mut Runner,
    words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    log: &str,
) -> Result<(), CheckGuestForcedActError> {
    let script: String = format!("rm --force /mnt/shared/{log}");
    let _printed: String = run_guest_script_with_words(
        runner,
        words,
        chosen,
        script.as_str(),
        "guest-remove-the-old-log.log",
        HOST_COMMAND_TIMEOUT_MS,
    )?;
    return Ok(());
}

/// Start one detached guest script through the runner and shared folder step.
fn start_detached<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    script: &str,
    log: &str,
    name_check: GuestNameCheck,
) -> Result<(), CheckGuestForcedActError> {
    // Share the runner and prepared state with the three shared callbacks.
    let cell: RefCell<&mut Runner> = RefCell::new(runner);
    let mut ensure = |guest: &GuestChosen, _words: &GuestScriptBackendWords| {
        let mut guard = cell.borrow_mut();
        let runner_ref: &mut Runner = &mut **guard;
        return ensure_guest_shared_folder(runner_ref, prepared, backend, guest);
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
        ARM_TIMEOUT_MS,
        name_check,
        words,
        &mut ensure,
        &mut run_required,
        &mut run_quiet,
    )?;
    return Ok(());
}

/// Run the forced act's own guest arm and check its pulled log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runTheArm(chosen);
/// ```
pub fn run_the_arm<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    options: &GuestDriverOptions,
) -> Result<(), CheckGuestForcedActError> {
    let chosen: GuestChosen = chosen_of(options);
    let words: GuestScriptBackendWords = backend_words_of(backend, chosen.name.as_str());
    // Remove the previous shared log, then start the arm detached.
    remove_old_shared_log(runner, &words, &chosen, ARM_SHARED_LOG)?;
    let script: String = arm_script(
        words.hostname_of(chosen.name.as_str()).as_str(),
        &EXPECTED_MARKERS,
    );
    start_detached(
        runner,
        prepared,
        backend,
        &words,
        &chosen,
        script.as_str(),
        ARM_SHARED_LOG,
        GuestNameCheck::None,
    )?;
    // Wait for the script's status line and pull its shared log.
    let _finished: String = complete_detached_with_runner(
        runner,
        &words,
        &chosen,
        ARM_SHARED_LOG,
        ARM_TIMEOUT_MS + FINISH_MARGIN_MS,
    )?;
    // Pull the arm's own evidence log and check every phase marker.
    let pulled: String = pull_log_with_runner(
        runner,
        &words,
        &chosen,
        "/forced-act-arm.log",
        "host-pull-arm.log",
    )?;
    require_log_markers(
        pulled.as_str(),
        &EXPECTED_MARKERS,
        "the pulled arm log",
        "the guest ran the arm without performing it",
    )?;
    if holds_line_starting_with(pulled.as_str(), "SKIPPED") {
        return Err(CheckGuestForcedActError::plain(String::from(
            "the pulled arm log holds a SKIPPED line, so the arm did not run",
        )));
    }
    return Ok(());
}

/// Run the `release-*` phases alone and check their pulled log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runTheReleasePhases(chosen);
/// ```
pub fn run_the_release_phases<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    options: &GuestDriverOptions,
) -> Result<(), CheckGuestForcedActError> {
    let chosen: GuestChosen = chosen_of(options);
    let words: GuestScriptBackendWords = backend_words_of(backend, chosen.name.as_str());
    remove_old_shared_log(runner, &words, &chosen, RELEASE_SHARED_LOG)?;
    let script: String = release_arm_script(
        words.hostname_of(chosen.name.as_str()).as_str(),
        &RELEASE_MARKERS,
    );
    start_detached(
        runner,
        prepared,
        backend,
        &words,
        &chosen,
        script.as_str(),
        RELEASE_SHARED_LOG,
        GuestNameCheck::None,
    )?;
    let _finished: String = complete_detached_with_runner(
        runner,
        &words,
        &chosen,
        RELEASE_SHARED_LOG,
        ARM_TIMEOUT_MS + FINISH_MARGIN_MS,
    )?;
    let pulled: String = pull_log_with_runner(
        runner,
        &words,
        &chosen,
        "/forced-act-release.log",
        "host-pull-release.log",
    )?;
    require_log_markers(
        pulled.as_str(),
        &RELEASE_MARKERS,
        "the pulled release log",
        "the guest ran the phases without performing it",
    )?;
    if holds_line_starting_with(pulled.as_str(), "SKIPPED") {
        return Err(CheckGuestForcedActError::plain(String::from(
            "the pulled release log holds a SKIPPED line, so the phases did not run",
        )));
    }
    return Ok(());
}

/// Push the built libtest archive and run the arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await pushTheLibtestBinary({ chosen });
/// await runTheArm(chosen);
/// ```
pub fn run_the_guest_arm<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    options: &GuestDriverOptions,
) -> Result<(), CheckGuestForcedActError> {
    push_the_libtest_binary(runner, prepared, backend, options)?;
    return run_the_arm(runner, prepared, backend, options);
}
