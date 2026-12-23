//! The forced-act guest driver's guest-step operations.
//!
//! What:
//!  Runs the recipe step,
//!  the arm,
//!  the release phases,
//!  the pushed archive and the measurement or stops-report step with the shared guest helpers.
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

/// Import the builder of the forced-act arm script.
/// What:
///     `arm_script(name, markers)` answers the guest script that unpacks the pushed libtest binary,
///     runs its forced-act arm tests and greps each marker.
/// Why:
///     `run_the_arm` starts that script detached in the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { armScript } from './check-guest-forced-act-arm-scripts.ts';
/// ```
use crate::check_guest_forced_act_arm_scripts::arm_script;
/// Import the builder of the `release-*` phase script.
/// What:
///     `release_arm_script(name, markers)` answers the guest script that runs only the release phase tests and greps
///     their markers.
/// Why:
///     `run_the_release_phases` starts that script detached in the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { releaseArmScript } from './check-guest-forced-act-arm-scripts.ts';
/// ```
use crate::check_guest_forced_act_arm_scripts::release_arm_script;
/// Import the shared-folder name the arm's log is copied to.
/// What:
///     `ARM_SHARED_LOG` is the `forced-act-arm.log` name inside the guest's shared folder,
///     which the script copies its own `/root/forced-act-arm.log` to.
/// Why:
///     `run_the_arm` removes that old shared log before starting and hands its name to the detached starter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_SHARED_LOG } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::ARM_SHARED_LOG;
/// Import the bound one forced-act guest script may take.
/// What:
///     `ARM_TIMEOUT_MS` is the milliseconds the detached arm or release script is given inside the guest;
///     the host's own wait adds `FINISH_MARGIN_MS` to it.
/// Why:
///     `start_detached` and the detached waits size their bounds from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_TIMEOUT_MS } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::ARM_TIMEOUT_MS;
/// Import the marker lines a green forced-act arm prints.
/// What:
///     `EXPECTED_MARKERS` is the captured list of lines the arm test prints for each forced-act claim.
/// Why:
///     `run_the_arm` greps them in the arm script and requires every one in the pulled log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EXPECTED_MARKERS } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::EXPECTED_MARKERS;
/// Import the extra wait the host gives a detached script past its own bound.
/// What:
///     `FINISH_MARGIN_MS` is the milliseconds the host waits beyond `ARM_TIMEOUT_MS` for a detached script's status
///     line.
/// Why:
///     The detached waits in `run_the_arm` and `run_the_release_phases` add it to the arm bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FINISH_MARGIN_MS } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::FINISH_MARGIN_MS;
/// Import the marker lines a green `release-*` phase set prints.
/// What:
///     `RELEASE_MARKERS` is the captured list of lines the release phase tests print for each claim.
/// Why:
///     `run_the_release_phases` greps them in the release script and requires every one in the pulled log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RELEASE_MARKERS } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::RELEASE_MARKERS;
/// Import the shared-folder name the release log is copied to.
/// What:
///     `RELEASE_SHARED_LOG` is the `forced-act-release.log` name inside the guest's shared folder,
///     which the release script copies its own `/root/forced-act-release.log` to.
/// Why:
///     `run_the_release_phases` removes that old shared log before starting and hands its name to the detached starter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RELEASE_SHARED_LOG } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::RELEASE_SHARED_LOG;
/// Import this driver's error type.
/// What:
///     `CheckGuestForcedActError` is the driver's failure value,
///     carrying the original error class name and the refusal sentence.
/// Why:
///     Every step here answers `Result<_, CheckGuestForcedActError>`,
///     so a refused script,
///     pull or missing marker keeps the class and words the ported tests assert.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error('the pulled arm log holds a SKIPPED line, so the arm did not run');
/// ```
use crate::check_guest_forced_act_error::CheckGuestForcedActError;
/// Import the execution helpers the driver's steps reuse.
/// What:
///     `backend_words_of(backend, name)` builds the backend words for one guest;
///     `chosen_of(options)` builds the chosen name and log folder;
///     `facts_of(options)` builds the guest facts record;
///     `pull_log_with_runner` pulls one guest log into the host log folder;
///     `require_log_markers` refuses a log missing a marker;
///     and `run_guest_script_with_words` runs one script through the shared step.
/// Why:
///     The arm and release steps build their words,
///     remove the old log and pull and check the evidence through these shared calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { backendWordsOf, chosenOf, factsOf, pullLogWithRunner, requireLogMarkers, runGuestScriptWithWords } from './check-guest-forced-act-execution.ts';
/// ```
use crate::check_guest_forced_act_execution::backend_words_of;
/// Import the builder of the chosen name and log folder.
/// What:
///     `chosen_of(options)` answers the `GuestChosen` holding the option's guest name and log folder.
/// Why:
///     The arm and release steps build one from the driver options to name their guest and find its logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = { name: options.name, logDir: options.logDir };
/// ```
use crate::check_guest_forced_act_execution::chosen_of;
/// Import the builder of the guest facts record.
/// What:
///     `facts_of(options)` answers the `GuestFacts` holding the option's guest name and log folder.
/// Why:
///     `run_recipe_step` hands that record to the shared recipe helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = { name: options.name, logDir: options.logDir };
/// ```
use crate::check_guest_forced_act_execution::facts_of;
/// Import the shared guest-log pull.
/// What:
///     `pull_log_with_runner(runner, words, chosen, guestPath, hostLog)` runs `mvm pull` through the shared host command
///     and answers the pulled log's text.
/// Why:
///     The arm and release steps pull their guest-side evidence log into the host log folder with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await pullLogWithRunner({ runner, words, chosen, guestPath: '/forced-act-arm.log', log: 'host-pull-arm.log' });
/// ```
use crate::check_guest_forced_act_execution::pull_log_with_runner;
/// Import the shared pulled-log marker check.
/// What:
///     `require_log_markers(text, markers, subject, because)` lists the markers the text lacks and refuses with a sentence
///     naming the first missing one and the reason it matters.
/// Why:
///     The arm and release steps prove their captured markers appeared before they accept the log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// requireLogMarkers({ text: pulled, markers: EXPECTED_MARKERS, subject: 'the pulled arm log', because: 'the guest ran the arm without performing it' });
/// ```
use crate::check_guest_forced_act_execution::require_log_markers;
/// Import the shared guest-script runner.
/// What:
///     `run_guest_script_with_words` runs one script in the guest under a bound through the runner and pulls its named
///     log.
/// Why:
///     `remove_old_shared_log` runs its one-line `rm` script through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runGuestScriptWithWords({ script: 'rm --force /mnt/shared/...', log: 'guest-remove-the-old-log.log' });
/// ```
use crate::check_guest_forced_act_execution::run_guest_script_with_words;
/// Import the shared libtest archive push.
/// What:
///     `push_the_libtest_binary(runner, prepared, backend, options)` archives the host-built test binary and pushes it to
///     the guest's shared folder.
/// Why:
///     `run_the_guest_arm` pushes the binary before it runs the arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await pushTheLibtestBinary({ chosen });
/// ```
use crate::check_guest_forced_act_libtest_binary::push_the_libtest_binary;
/// Import the shared detached-script completion.
/// What:
///     `complete_detached_with_runner` waits for one detached guest script's status line through the runner and pulls its
///     log into the chosen folder.
/// Why:
///     The arm and release steps wait for the detached script they started with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await completeDetachedWithRunner({ runner, words, chosen, log: ARM_SHARED_LOG, finishTimeoutMilliseconds: ARM_TIMEOUT_MS + FINISH_MARGIN_MS });
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_completion::complete_detached_with_runner;
/// Import the shared shared-folder preparation.
/// What:
///     `ensure_guest_shared_folder` makes the guest's shared folder once and records the guest in `PreparedGuests`.
/// Why:
///     `start_detached` passes a closure over it to the shared detached starter,
///     so the folder exists before the script's log is written there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await ensureTheGuestSharedFolder({ chosen });
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;
/// Import the shared recipe step runner.
/// What:
///     `recipe(runner, facts, step, extraWords, backend)` runs one ZFS guest recipe step with the given extra argument
///     words.
/// Why:
///     `run_recipe_step` delegates its create,
///     prepare and destroy steps to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recipe({ chosen, step, extraArgumentWords });
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::recipe;
/// Import the injectable program boundary every command runs through.
/// What:
///     `ProgramRunner` is the trait a runner implements to run steps and host queries;
///     a production runner starts real `mvm`,
///     and a scripted runner records the commands instead.
/// Why:
///     Every step here is generic in `Runner: ProgramRunner` so tests pass a recording stand-in and run no guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the two shared step runners the detached starter calls.
/// What:
///     `run_required_step_command` runs one step request and returns its status or a refusal;
///     `run_quiet_step_command` runs one whose output a run does not read.
/// Why:
///     `start_detached` passes both closures to `start_detached_guest_script`,
///     one for the required step and one for the quiet step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runQuietStepCommand, runRequiredStepCommand } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::{
    run_quiet_step_command,
    run_required_step_command,
};
/// Import the resolved guest backend record.
/// What:
///     `GuestBackend` names the backend,
///     its `mvm` argument words and its hostname rule.
/// Why:
///     Each step here takes the resolved backend to build its recipe step,
///     shared folder,
///     detached start and log pull.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the bound one host command may take.
/// What:
///     `HOST_COMMAND_TIMEOUT_MS` is the milliseconds one host command may take.
/// Why:
///     `remove_old_shared_log` bounds its one-line `rm` guest call with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HOST_COMMAND_TIMEOUT_MS } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
/// Import the shared parsed driver options record.
/// What:
///     `GuestDriverOptions` holds the parsed step,
///     guest name,
///     log folder and `--keep-guest` flag.
/// Why:
///     Each step here reads the chosen name and log folder from it,
///     and the dispatch passes the run's options to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestDriverOptions = { step: string; name: string; logDir: string; keepGuest: boolean };
/// ```
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
/// Import the shared pulled-log line scan.
/// What:
///     `holds_line_starting_with(text, word)` tells whether any line of the text begins with the given word.
/// Why:
///     The arm and release steps refuse a pulled log holding a `SKIPPED` line,
///     because a skipped test binary exits zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsLineStartingWith } from './mvm-guest-arm-log.ts';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::holds_line_starting_with;
/// Import the provider-aware backend words record.
/// What:
///     `GuestScriptBackendWords` holds the guest name words,
///     hostname rule and shared folder that guest script helpers read.
/// Why:
///     The arm and release steps build one for their guest and pass it to the log removal,
///     the detached start and the completion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptBackendWords } from './mvm-guest-backend-words.ts';
/// ```
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder,
///     the values every command and log path is built from.
/// Why:
///     Each step builds one from the options to name its guest and find its logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the shared detached guest script starter.
/// What:
///     `start_detached_guest_script` builds a detached script's command line,
///     makes the shared folder through the closures it is given,
///     starts it and writes its log.
/// Why:
///     `start_detached` wraps it with the driver's runner,
///     prepared state and arm bound to start an arm or release script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startDetachedGuestScript } from './mvm-guest-detached-script.ts';
/// ```
use git_policy_cli_container_tests::guest_script_detached_start::start_detached_guest_script;
/// Import the choice of whether a started script's hostname check runs.
/// What:
///     `GuestNameCheck` says whether a detached guest script checks the guest's hostname before running its words.
/// Why:
///     `start_detached` passes the caller's choice through to the shared detached starter,
///     and both arm steps start with the check off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestNameCheck } from './mvm-guest-script.ts';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers each guest name whose shared folder was already made,
///     so a later push skips preparing it again.
/// Why:
///     Each step here receives a borrowed preparation state and hands it to the push or detached start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the two request records the detached starter's closures take.
/// What:
///     `GuestStepCommandRequest` holds a logged step's log folder,
///     program,
///     argument words,
///     log and bound;
///     `GuestQuietCommandRequest` is the same without a log.
/// Why:
///     `start_detached` writes one closure over each record type to hand to the shared starter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface GuestStepCommandRequest { logDirectory: string; program: string; argumentWords: string[]; log: string; timeoutMilliseconds: number }
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
/// Import the shared mutable cell the detached starter's closures borrow through.
/// What:
///     `RefCell` lets a value be borrowed mutably through a shared reference,
///     checking the borrow at run time instead of compile time (its sync sibling is `Mutex`).
/// Why:
///     `start_detached` hands three closures to the shared starter,
///     and each needs the same runner mutably at call time;
///     the cell is what lets all three share it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cell = { current: runner };
/// ```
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
