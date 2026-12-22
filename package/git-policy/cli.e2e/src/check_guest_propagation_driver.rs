//! What:
//!  The propagation guest driver's build,
//!  arm run,
//!  step dispatch and whole-run lifecycle.
//! Why:
//!  It ports `e2e/propagation-step-guest.ts` onto the shared guest operations,
//!  keeping its exact commands,
//!  logs,
//!  refusal order and multiple-failure output.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_propagation_fixture::DEFAULT_GUEST_NAME;
use crate::check_guest_propagation_guest_work::{
    build_in_guest,
    run_arm,
};
use crate::check_guest_propagation_options::{
    PropagationStep,
    parse_step,
};
use crate::check_guest_propagation_whole_run::all;
use crate::check_guest_shutdown_unmount_environment::supervisor_runner_from_environment;
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::select_guest_cli;
use git_policy_cli_container_tests::guest_execution_host_command::recipe;
use git_policy_cli_container_tests::guest_execution_program_runner::{
    ProgramRunner,
    SupervisorProgramRunner,
};
use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;
use git_policy_cli_container_tests::guest_options_backend::GUEST_BACKEND_ENV_VAR;
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use std::fs::DirBuilder;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;

/// Make the run's log folder with the owner-only mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// ```
fn make_log_folder(log_directory: &str) -> Result<(), GuestScriptRefusal> {
    // Ask the recursive builder for the captured owner-only mode.
    // Why: The TypeScript driver makes the log folder after validating the
    // step and before any child starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(logDir, { recursive: true, mode: 0o700 });
    // ```
    let mut builder: DirBuilder = DirBuilder::new();
    builder.recursive(true);
    builder.mode(FOLDER_MODE);
    return match builder.create(log_directory) {
        Ok(()) => Ok(()),
        Err(error) => Err(GuestScriptRefusal::plain(error.to_string())),
    };
}

fn dispatch_step<Runner: ProgramRunner, Reporter: GuestRunReporter>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    package_root: &Path,
    options: &GuestDriverOptions,
    step: PropagationStep,
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal> {
    // Build the smaller chosen guest record for the build and run steps.
    // Why: Those helpers take guest facts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = { name: options.name, logDir: options.logDir };
    // ```
    let chosen: GuestChosen = GuestChosen {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    // Copy the facts the three recipe steps take.
    // Why: The shared recipe binding takes name and log folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const facts = { name: options.name, logDir: options.logDir };
    // ```
    let facts: GuestFacts = GuestFacts {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    // Dispatch the validated step word to its body.
    // Why: The TypeScript table maps each word to one function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await steps[step](chosen);
    // ```
    return match step {
        PropagationStep::Create => recipe(runner, &facts, "create", &[], &target.backend),
        PropagationStep::Prepare => recipe(runner, &facts, "prepare", &[], &target.backend),
        PropagationStep::Destroy => recipe(runner, &facts, "destroy", &[], &target.backend),
        PropagationStep::Build => build_in_guest(runner, prepared, target, &chosen, package_root),
        PropagationStep::Run => run_arm(runner, prepared, target, &chosen),
        PropagationStep::All => all(runner, prepared, target, package_root, options, reporter),
    };
}

/// Validate one step,
/// make the log folder and run it with prebuilt shared state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = steps[chosen.step];
/// if (step === undefined) throw new Error(...);
/// await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// await step(chosen);
/// ```
pub fn run_the_step<Runner: ProgramRunner, Reporter: GuestRunReporter>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    package_root: &Path,
    options: &GuestDriverOptions,
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal> {
    // Parse the step before making the log folder.
    // Why: A refused step leaves no folder behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = steps[chosen.step];
    // if (step === undefined) throw new Error(...);
    // ```
    let step: PropagationStep = parse_step(options.step.as_str())?;
    // Make the run's owner-only log folder.
    // Why: Every step after validation writes its logs there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
    // ```
    make_log_folder(options.log_dir.as_str())?;
    // Run the validated step.
    // Why: Dispatch stays one match over the typed step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await step(chosen);
    // ```
    return dispatch_step(
        runner,
        prepared,
        target,
        package_root,
        options,
        step,
        reporter,
    );
}

/// Read one backend word from an inherited environment list.
fn environment_word(
    environment: &[(String, String)],
    name: &str,
) -> Option<String> {
    // Find the named variable and copy its value.
    // Why: The driver reads the environment as a value rather than process
    // state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = environment.find(([key]) => key === name)?.[1];
    // ```
    return environment
        .iter()
        .find(|(key, _value)| return key == name)
        .map(|(_key, value)| return value.clone());
}

/// Resolve the backend,
/// validate the step,
/// make the log folder and run one driver call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// guestBackend();
/// const chosen = guestDriverOptions({ argv, defaultName: 'zfs-r6-propagation', defaultLogDir });
/// await runTheStep(chosen);
/// ```
pub fn run_driver<Reporter: GuestRunReporter>(
    argv: &[String],
    inherited_environment: &[(String, String)],
    default_log_directory: &str,
    package_root: &Path,
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal> {
    // Read the process backend word from the inherited environment.
    // Why: The shared selector takes the environment word as a value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const envWord = inherited[GUEST_BACKEND_ENV_VAR];
    // ```
    let env_word: Option<String> = environment_word(inherited_environment, GUEST_BACKEND_ENV_VAR);
    // Select the shared options and resolve the backend.
    // Why: A missing or unknown backend refuses before the step lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = guestDriverOptions({ argv, defaultName: DEFAULT_GUEST_NAME, defaultLogDir });
    // guestBackend();
    // ```
    let selection = select_guest_cli(
        argv,
        DEFAULT_GUEST_NAME,
        default_log_directory,
        env_word.as_deref(),
    );
    // Turn a backend refusal into the driver's plain Error.
    // Why: The TypeScript backend resolver throws a plain Error class.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = guestBackend();
    // ```
    let backend = match selection.backend {
        Ok(found) => found,
        Err(error) => {
            return Err(GuestScriptRefusal::plain(error.message().to_owned()));
        }
    };
    // Keep the parsed shared options.
    // Why: Step validation and dispatch read the same record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = selection.options;
    // ```
    let options: GuestDriverOptions = selection.options;
    // Parse the step word before creating anything.
    // Why: An unknown step leaves no log folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = steps[options.step];
    // if (step === undefined) throw new Error(...);
    // ```
    let step: PropagationStep = parse_step(options.step.as_str())?;
    // Make the run's owner-only log folder.
    // Why: The TypeScript driver makes it before starting any step child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
    // ```
    make_log_folder(options.log_dir.as_str())?;
    // Resolve the concrete backend target for this guest name.
    // Why: The shared script helpers take both backend records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = guestBackend();
    // ```
    let target: AdoptionGuestTarget =
        AdoptionGuestTarget::for_process(backend, options.name.as_str());
    // Build the production runner with the inherited child environment.
    // Why: A named CHECK_HOME gives children the check's disposable folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const given = await environmentAGuestDriversChildIsGiven();
    // ```
    let mut runner: SupervisorProgramRunner =
        match supervisor_runner_from_environment(inherited_environment) {
            Ok(built) => built,
            Err(error) => {
                return Err(GuestScriptRefusal::plain(error.to_string()));
            }
        };
    // Start with no guest shared folder prepared.
    // Why: One process remembers each guest's preparation once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prepared = new Set();
    // ```
    let mut prepared: PreparedGuests = PreparedGuests::new();
    // Run the validated step.
    // Why: All dispatch and error ordering now follow the typed step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await step(chosen);
    // ```
    return dispatch_step(
        &mut runner,
        &mut prepared,
        &target,
        package_root,
        &options,
        step,
        reporter,
    );
}
