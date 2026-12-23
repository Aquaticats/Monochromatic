//! What:
//!  The propagation guest driver's build,
//!  arm run,
//!  step dispatch and whole-run lifecycle.
//! Why:
//!  It ports `e2e/propagation-step-guest.ts` onto the shared guest operations,
//!  keeping its exact commands,
//!  logs,
//!  refusal order and multiple-failure output.

/// Import the resolved backend target record.
/// What:
///     `AdoptionGuestTarget` pairs a `GuestBackend` with the guest-name words and hostname rule.
/// Why:
///     The step dispatch and the driver build one target to hand the recipe,
///     build and arm steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AdoptionGuestTarget } from './adoption-guest-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// Import the propagation driver's default guest name.
/// What:
///     `DEFAULT_GUEST_NAME` is `zfs-r6-propagation`,
///     the guest name a run uses when `--name` names none.
/// Why:
///     `run_driver` passes it to the shared guest option selector as the name default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_GUEST_NAME } from './check-guest-propagation-fixture.ts';
/// ```
use crate::check_guest_propagation_fixture::DEFAULT_GUEST_NAME;
/// Import the two guest work operations the build and run steps call.
/// What:
///     `build_in_guest` pushes the snapshot,
///     clears the old build log and builds the crate's library tests detached;
///     `run_arm` clears the old arm log,
///     runs the arm detached,
///     pulls its log and requires its markers.
/// Why:
///     `dispatch_step` calls the first for the `build` step,
///     the second for `run`,
///     and the whole-run lifecycle calls both for `all`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildInGuest, runArm } from './check-guest-propagation-guest-work.ts';
/// ```
use crate::check_guest_propagation_guest_work::{
    build_in_guest,
    run_arm,
};
/// Import the typed step names and their parser.
/// What:
///     `PropagationStep` names the six steps the driver accepts;
///     `parse_step` maps one step word to its variant and refuses any other with `GuestScriptRefusal`.
/// Why:
///     Both run entry points parse the step word before making the log folder,
///     so an unknown word leaves no folder behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseStep, type PropagationStep } from './check-guest-propagation-options.ts';
/// ```
use crate::check_guest_propagation_options::{
    PropagationStep,
    parse_step,
};
/// Import the whole-run lifecycle of the propagation driver.
/// What:
///     `all` runs create,
///     prepare,
///     build-and-arm and destroy through the shared whole-run order.
/// Why:
///     `dispatch_step` hands the `all` step word to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { all } from './check-guest-propagation-whole-run.ts';
/// ```
use crate::check_guest_propagation_whole_run::all;
/// Import the shared construction of the production runner from an inherited environment.
/// What:
///     `supervisor_runner_from_inherited_environment(pairs)` builds a `SupervisorProgramRunner` from the process
///     environment the executable inherited.
/// Why:
///     `run_driver` receives that environment as records and builds its real runner from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { supervisorRunnerFromInheritedEnvironment } from './guest-check-home.ts';
/// ```
use crate::guest_check_home::supervisor_runner_from_inherited_environment;
/// Import the shared selector of options and backend for one command line.
/// What:
///     `select_guest_cli(argv, defaultName, defaultLogDir, envWord)` parses the shared guest flags,
///     resolves the backend from the command line or the environment word,
///     and answers both or the shared backend refusal.
/// Why:
///     `run_driver` takes both records from it so its flags,
///     defaults and backend refusal stay the shared ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { selectGuestCli } from './guest-execution-hooks.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::select_guest_cli;
/// Import the shared recipe step runner.
/// What:
///     `recipe(runner, facts, step, extraWords, backend)` runs one ZFS guest recipe step.
/// Why:
///     `dispatch_step` runs the create,
///     prepare and destroy steps through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recipe } from './mvm-guest-host-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::recipe;
/// Import the injectable program boundary and its production implementation.
/// What:
///     `ProgramRunner` is the trait a runner implements to run steps and host queries;
///     `SupervisorProgramRunner` is the production implementation that starts each command as a supervised process
///     group.
/// Why:
///     `dispatch_step` and `run_the_step` are generic in `ProgramRunner`,
///     and `run_driver` builds one `SupervisorProgramRunner` from the inherited environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SupervisorProgramRunner, type ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::{
    ProgramRunner,
    SupervisorProgramRunner,
};
/// Import the trait the driver's whole-run messages are reported through.
/// What:
///     `GuestRunReporter` is the trait the whole-run lifecycle reports a kept guest,
///     an uncreated guest and a failed destroy through.
/// Why:
///     `run_the_step` and `run_driver` take a borrowed reporter and pass it to the `all` step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestRunReporter } from './mvm-guest-whole-run.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;
/// Import the name of the environment variable that chooses the backend.
/// What:
///     `GUEST_BACKEND_ENV_VAR` is `MVM_BACKEND`,
///     the variable the backend resolver reads when the command line names none.
/// Why:
///     `run_driver` reads that variable out of the inherited environment list to pass it to the selector.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GUEST_BACKEND_ENV_VAR } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GUEST_BACKEND_ENV_VAR;
/// Import the mode the log folder is created with.
/// What:
///     `FOLDER_MODE` is the octal mode `0o700` a created log folder receives.
/// Why:
///     `make_log_folder` sets the folder it creates to it so one run's logs stay closed to other accounts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_MODE } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
/// Import the guest facts record the recipe step takes.
/// What:
///     `GuestFacts` holds the guest's name and log folder.
/// Why:
///     `dispatch_step` builds one from the parsed options for the recipe steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// Import the shared parsed driver options record.
/// What:
///     `GuestDriverOptions` holds the parsed step,
///     guest name,
///     log folder and `--keep-guest` flag.
/// Why:
///     The two entry points read the step,
///     name and log folder from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestDriverOptions = { step: string; name: string; logDir: string; keepGuest: boolean };
/// ```
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder.
/// Why:
///     `dispatch_step` builds one from the options for the build and run steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the typed refusal every step answers with.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     Both entry points answer `Result<(), GuestScriptRefusal>`,
///     and a backend refusal is wrapped as a plain error the way the TypeScript resolver threw it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error('unknown step no-such-step; give create, prepare, build, run, destroy or all');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers each guest name whose shared folder was already made.
/// Why:
///     `run_the_step` receives its caller's preparation state and `run_driver` starts an empty one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the directory builder the log folder is made with.
/// What:
///     `DirBuilder` creates a folder and its missing parents,
///     with its options set before creation;
///     the sibling `create_dir_all` takes no mode.
/// Why:
///     `make_log_folder` needs the recursive flag and the owner-only mode,
///     which only `DirBuilder` takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(logDir, { recursive: true, mode: 0o700 });
/// ```
use std::fs::DirBuilder;
/// Import the Unix extension trait that states a directory builder's permission bits.
/// What:
///     `DirBuilderExt` is the trait whose `mode` sets the permission bits on a `DirBuilder` before it creates a folder.
/// Why:
///     `make_log_folder` calls `builder.mode(FOLDER_MODE)`,
///     which does not compile unless this trait is in scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(logDir, { recursive: true, mode: 0o700 });
/// ```
use std::os::unix::fs::DirBuilderExt;
/// Import the borrowed filesystem path type.
/// What:
///     `Path` is a borrowed filesystem path,
///     whose owned sibling is `PathBuf`;
///     the entry points borrow the package root from their caller.
/// Why:
///     The package root is only read to push the snapshot,
///     so it is borrowed for the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const packageRoot = resolve(import.meta.dirname, '../../..');
/// ```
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

/// What:
///     `fn dispatch_step` runs the validated step:
///     create,
///     prepare and destroy through the shared recipe,
///     `build` with the snapshot push and detached build,
///     `run` with the detached arm and its markers,
///     and `all` through the whole-run lifecycle.
/// Why:
///     Both entry points parse the step word first and hand the typed step here,
///     so the step table is one match and no entry point repeats its bodies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dispatchStep({ runner, prepared, target, packageRoot, options, step, reporter }): Promise<void> { return steps[step](chosen); }
/// ```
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
        supervisor_runner_from_inherited_environment(inherited_environment)?;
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
