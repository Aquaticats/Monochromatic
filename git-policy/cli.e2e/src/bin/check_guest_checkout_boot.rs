//! What:
//!  The checkout boot guest driver executable.
//! Why:
//!  It keeps the TypeScript driver's step words,
//!  flags,
//!  defaults,
//!  backend resolution and output while running the shared program supervisor.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the runner that starts each child command through the shared supervisor.
///
/// What:
///     `SupervisorProgramRunner` starts commands through the shared process supervisor,
///     with an optional replaced child environment;
///     its sibling a plain spawn would skip the supervisor's deadlines and capture.
/// Why:
///     every guest command the driver starts runs under the supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SupervisorProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
/// Import the reporter that prints kept guests and errors.
///
/// What:
///     `TerminalGuestRunReporter` prints kept guests on stdout and errors on stderr;
///     its sibling a silent reporter would hide a kept guest a person must remove.
/// Why:
///     the driver's report is the one a person reads after the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TerminalGuestRunReporter } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::TerminalGuestRunReporter;
/// Import the backend record the driver's resolution answers with.
///
/// What:
///     `GuestBackend` is one resolved `mvm` backend with its command word and defaults;
///     its sibling a bare word would lose the backend's own words.
/// Why:
///     the binary resolves the backend before it starts any child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestBackend } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the typed refusal of the guest script helpers.
///
/// What:
///     `GuestScriptRefusal` keeps the refusal's own class name and sentence;
///     its sibling a bare `String` would lose the class name captured refusals compare.
/// Why:
///     every validation and run step the binary reports answers in this refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the default guest name the command line falls back on.
///
/// What:
///     `DEFAULT_GUEST_NAME` is the guest name used when the command line names none;
///     its sibling a literal here would drift from the other checkout boot drivers.
/// Why:
///     the driver hands its default name to the shared driver loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_GUEST_NAME } from './check-guest-checkout-boot-constants.ts';
/// ```
use git_policy_cli_e2e::check_guest_checkout_boot_constants::DEFAULT_GUEST_NAME;
/// Import the driver's config record and run loop.
///
/// What:
///     `CheckoutBootDriverConfig` holds the default name,
///     log folder,
///     package root,
///     home and environment the driver loop reads,
///     and `run_driver` runs one validated step word;
///     their sibling running the steps inline would repeat the whole loop here.
/// Why:
///     the binary calls the shared driver loop with one config record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runDriver, type CheckoutBootDriverConfig } from './check-guest-checkout-boot-driver.ts';
/// ```
use git_policy_cli_e2e::check_guest_checkout_boot_driver::{
    CheckoutBootDriverConfig,
    run_driver,
};
/// Import the migration doctor's fault reading step.
///
/// What:
///     `doctor_report_step` answers the reading step for an environment fault word,
///     absent when none is named;
///     its sibling ignoring the fault would let the step pass as if healthy.
/// Why:
///     the step 19 fault variable must refuse before any child starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { doctorReportStep } from './check-guest-checkout-boot-migration-doctor.ts';
/// ```
use git_policy_cli_e2e::check_guest_checkout_boot_migration_doctor::doctor_report_step;
/// Import the migration unmounted reading step.
///
/// What:
///     `unmounted_entry_step` answers the covered-entry reading step for one fault word,
///     empty when none is named;
///     its sibling ignoring the fault would let the step pass as if healthy.
/// Why:
///     the step 19 unmounted fault variable must refuse before any child starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { unmountedEntryStep } from './check-guest-checkout-boot-migration-unmounted.ts';
/// ```
use git_policy_cli_e2e::check_guest_checkout_boot_migration_unmounted::unmounted_entry_step;
/// Import the driver's option readers and backend resolution.
///
/// What:
///     `clap_checked_words` passes one command line through clap's grammar and answers its words,
///     `default_log_folder` is the host log folder used when `--log-dir` is absent,
///     `is_known_step` tells whether a word names a step this driver runs,
///     `parse_options` reads the driver options with the package's own defaults,
///     and `resolve_driver_backend` resolves `--backend` or `MVM_BACKEND`;
///     their sibling a hand parser would drift from the driver's refusals.
/// Why:
///     the binary keeps the TypeScript driver's step words,
///     flags and defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { clapCheckedWords, defaultLogFolder, isKnownStep, parseOptions, resolveDriverBackend } from './check-guest-checkout-boot-options.ts';
/// ```
use git_policy_cli_e2e::check_guest_checkout_boot_options::{
    clap_checked_words,
    default_log_folder,
    is_known_step,
    parse_options,
    resolve_driver_backend,
};
/// Import the home directory reader and the check-home runner.
///
/// What:
///     `process_home_directory` answers `HOME` even when empty and otherwise reads the account's password entry,
///     and `supervisor_runner_from_environment` gives children the check environment when CHECK_HOME is named;
///     their sibling reading the process directly would ignore a check home a test named.
/// Why:
///     the binary hands its child commands the home and environment the run names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { processHomeDirectory, supervisorRunnerFromEnvironment } from './guest-check-home.ts';
/// ```
use git_policy_cli_e2e::guest_check_home::{
    process_home_directory,
    supervisor_runner_from_environment,
};
/// Import the sorted map the process environment is copied into.
///
/// What:
///     `BTreeMap<String, String>` is a sorted map of owned names to owned values;
///     its sibling `HashMap` keeps no order and would make a refusal's listed names unstable.
/// Why:
///     the binary reads the process environment once into this ordered map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = new Map(Object.entries(process.env));
/// ```
use std::collections::BTreeMap;
/// Import the exit status type the main function answers with.
///
/// What:
///     `ExitCode` is the status a Rust `main` returns;
///     its sibling `std::process::exit` would end the process without unwinding.
/// Why:
///     the binary reports a refusal as a nonzero exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
use std::process::ExitCode;

/// Copy this process's environment into a sorted map the driver reads.
///
/// What:
///     answers every name and value of this process's environment in sorted order;
///     its sibling `std::env::var` would read one name at a time.
/// Why:
///     the driver resolves its backend and reads its fault variables from one map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processEnvironment(): Map<string, string> { return new Map(Object.entries(process.env)); }
/// ```
fn process_environment() -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in std::env::vars() {
        environment.insert(name, value);
    }
    return environment;
}

/// Refuse an unknown step and any named fault word before the driver starts a child.
///
/// What:
///     resolves the backend,
///     runs the two fault reading steps when their variables are set,
///     and refuses an unknown step word;
///     its sibling checking after the run would let a child start under a refused step.
/// Why:
///     a wrong command line or a planted fault ends the run before any guest work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function validateBeforeChildren(argv: string[], environment: Map<string, string>): Promise<void>
/// ```
fn validate_before_children(
    argv: &[String],
    environment: &BTreeMap<String, String>,
) -> Result<(), GuestScriptRefusal> {
    let _backend: GuestBackend =
        resolve_driver_backend(argv, environment.get("MVM_BACKEND").map(String::as_str))?;
    if let Some(name) = environment.get("STEP19_MIGRATION_DOCTOR_FAULT") {
        let _step = doctor_report_step(Some(name.as_str()))?;
    }
    let unmounted: String = environment
        .get("STEP19_MIGRATION_UNMOUNTED_FAULT")
        .cloned()
        .unwrap_or_default();
    let _unmounted = unmounted_entry_step(unmounted.as_str())?;
    let options = parse_options(argv);
    if options.step != "all" && !is_known_step(options.step.as_str()) {
        return Err(
            git_policy_cli_e2e::check_guest_checkout_boot_options::unknown_step_refusal(
                options.step.as_str(),
            ),
        );
    }
    return Ok(());
}

/// Read one command line and run its step through the shared driver loop.
///
/// What:
///     checks the words through clap,
///     validates them,
///     builds the runner,
///     package root,
///     home folder and driver config,
///     and runs the driver;
///     its sibling `main` would mix the exit status into the steps.
/// Why:
///     `main` needs one call that answers a typed refusal to print and exit on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runCommandLine(rawArgs: string[], environment: Map<string, string>): Promise<void>
/// ```
fn run_command_line(
    raw_args: &[String],
    environment: &BTreeMap<String, String>,
) -> Result<(), GuestScriptRefusal> {
    let words: Vec<String> = match clap_checked_words(raw_args) {
        Ok(parsed) => parsed,
        Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
    };
    validate_before_children(words.as_slice(), environment)?;
    let mut runner: SupervisorProgramRunner = supervisor_runner_from_environment(environment)?;
    let package_root = git_policy_cli_e2e::measure_guest_zfs_step_22::checkout_package_root()?;
    let process_home: String = process_home_directory(environment)?;
    let config: CheckoutBootDriverConfig = CheckoutBootDriverConfig {
        default_name: DEFAULT_GUEST_NAME.to_owned(),
        default_log_dir: default_log_folder(),
        package_root,
        process_home,
        environment: environment.clone(),
    };
    let mut reporter: TerminalGuestRunReporter = TerminalGuestRunReporter;
    return run_driver(words.as_slice(), &config, &mut runner, &mut reporter);
}

/// Run the checkout boot driver and answer its exit status.
///
/// What:
///     reads the process's argument words and environment,
///     runs the command line,
///     and prints a refusal's class name and sentence before answering status 1;
///     its sibling `std::process::exit` would skip the flush of its printed line.
/// Why:
///     this is the executable entry a person or test invokes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): number
/// ```
fn main() -> ExitCode {
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let environment: BTreeMap<String, String> = process_environment();
    return match run_command_line(raw_args.as_slice(), &environment) {
        Ok(()) => ExitCode::from(0),
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            ExitCode::from(1)
        }
    };
}
