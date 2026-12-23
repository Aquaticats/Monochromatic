//! What:
//!  The top-level reusable entry point of the Sanoid snapshot schedule guest driver,
//!  its typed failure channel and the log-folder creation it performs after step validation.
//! Why:
//!  The executable and the reference tests call one function that resolves the backend,
//!  reads options,
//!  rejects an unknown step before creating a log folder,
//!  creates the folder and runs the chosen step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const backend = guestBackend();
//! const chosen = options();
//! const step = steps.get(chosen.step);
//! if (step === undefined) throw new GuestDriverError(`unknown step '${chosen.step}'; use ...`);
//! await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
//! await step(chosen);
//! ```

/// Import the backend record and the backend resolution refusal.
/// What:
///     `GuestBackend` owns the selected backend,
///     `GuestBackendChoiceError` carries the no-backend or unknown-backend sentence,
///     and the driver's own option and step helpers build the rest;
///     the sibling `GuestDriverError` is the refusal type for steps.
/// Why:
///     The run keeps backend failures distinct from guest step refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = guestBackend();
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the backend resolution refusal record.
/// What:
///     `GuestBackendChoiceError` carries the no-backend or unknown-backend sentence beside its `Error` class name.
/// Why:
///     The run's failure enum keeps a backend refusal apart from a step refusal because the class names differ.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackendChoiceError } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend_resolution::GuestBackendChoiceError;
/// Import the guest driver options record and chosen/refusal records.
/// What:
///     `GuestDriverOptions` holds the parsed step,
///     name,
///     log folder and keep flag;
///     `GuestChosen` holds the name and folder the steps use;
///     `GuestScriptRefusal` carries step refusals,
///     and `ProgramRunner` runs their commands.
/// Why:
///     The run converts parsed options into the records every step expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestDriverOptions } from './mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the shared parsed driver options record.
/// What:
///     `GuestDriverOptions` holds the parsed step,
///     guest name,
///     log folder and `--keep-guest` flag.
/// Why:
///     The run reads the step word and log folder from these options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestDriverOptions } from './mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder.
/// Why:
///     The run builds one from the parsed options for the chosen step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the typed refusal step helpers answer with.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     A refused step reaches the run's failure enum as one and the log-folder creation answers one as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(error.message);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the shared folder mode constant.
/// What:
///     `FOLDER_MODE` is the owner-only `0700` mode a driver's folders use;
///     the sibling `LOG_FILE_MODE` is the `0600` file mode.
/// Why:
///     The log folder is created owner-only like the TypeScript driver's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_MODE } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
/// Import the fixed default guest name and the driver's option/environment helpers.
/// What:
///     `DEFAULT_GUEST_NAME` is the default guest name,
///     `default_check_guest_snapshot_schedule_log_directory` computes the default log folder,
///     `read_check_guest_snapshot_schedule_options` parses argv,
///     `check_guest_snapshot_schedule_backend` resolves the backend,
///     and the environment type supplies provider lookup values;
///     the sibling constants hold scripts and timeouts.
/// Why:
///     The top-level function composes these shared operations in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // driver constants and helpers.
/// ```
use crate::check_guest_snapshot_schedule_constants::DEFAULT_GUEST_NAME;
/// Import the borrowed run context.
/// What:
///     `CheckGuestSnapshotScheduleRunContext` carries the backend,
///     package root and host environment.
/// Why:
///     The run builds one from its resolved backend and inputs and hands it to the chosen step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // backend, packageRoot and the host environment are module-level.
/// ```
use crate::check_guest_snapshot_schedule_context::CheckGuestSnapshotScheduleRunContext;
/// Import the driver's create step.
/// What:
///     `run_check_guest_snapshot_schedule_create_step` reads the machine listing and runs the recipe's create step.
/// Why:
///     The run dispatches the `create` step word to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCheckGuestSnapshotScheduleCreateStep } from './check-guest-snapshot-schedule-create-step.ts';
/// ```
use crate::check_guest_snapshot_schedule_create_step::run_check_guest_snapshot_schedule_create_step;
/// Import the host environment record.
/// What:
///     `CheckGuestSnapshotScheduleEnvironment` holds the home folder and the provider record override.
/// Why:
///     The run takes one from its caller and stores it in the run context for provider-record lookups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckGuestSnapshotScheduleEnvironment } from './check-guest-snapshot-schedule-environment.ts';
/// ```
use crate::check_guest_snapshot_schedule_environment::CheckGuestSnapshotScheduleEnvironment;
/// Import the driver's prepare,
/// build and arm steps.
/// What:
///     `run_check_guest_snapshot_schedule_prepare_step`,
///     `run_check_guest_snapshot_schedule_build_step` and `run_check_guest_snapshot_schedule_arm_step` run those three
///     parts inside the guest.
/// Why:
///     The run dispatches the `prepare`,
///     `build` and `arm` step words to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCheckGuestSnapshotScheduleArmStep, runCheckGuestSnapshotScheduleBuildStep, runCheckGuestSnapshotSchedulePrepareStep } from './check-guest-snapshot-schedule-guest-steps.ts';
/// ```
use crate::check_guest_snapshot_schedule_guest_steps::{
    run_check_guest_snapshot_schedule_arm_step,
    run_check_guest_snapshot_schedule_build_step,
    run_check_guest_snapshot_schedule_prepare_step,
};
/// Import the driver's destroy and all steps.
/// What:
///     `run_check_guest_snapshot_schedule_destroy_step` keeps or destroys the guest,
///     and `run_check_guest_snapshot_schedule_all_step` runs create through destroy in order.
/// Why:
///     The run dispatches the `destroy` and `all` step words to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCheckGuestSnapshotScheduleAllStep, runCheckGuestSnapshotScheduleDestroyStep } from './check-guest-snapshot-schedule-lifecycle.ts';
/// ```
use crate::check_guest_snapshot_schedule_lifecycle::{
    run_check_guest_snapshot_schedule_all_step,
    run_check_guest_snapshot_schedule_destroy_step,
};
/// Import the driver's option,
/// backend and step helpers.
/// What:
///     `CheckGuestSnapshotScheduleStep` names the six step words;
///     `read_check_guest_snapshot_schedule_options` parses argv with the defaults;
///     `check_guest_snapshot_schedule_backend` resolves the backend;
///     `check_guest_snapshot_schedule_step` maps a step word to its variant;
///     `default_check_guest_snapshot_schedule_log_directory` builds the default log folder and
///     `unknown_check_guest_snapshot_schedule_step_message` formats the unknown-step sentence.
/// Why:
///     The run validates the step,
///     resolves the backend,
///     builds the log folder and dispatches through these helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
/// ```
use crate::check_guest_snapshot_schedule_options::{
    CheckGuestSnapshotScheduleStep,
    check_guest_snapshot_schedule_backend,
    check_guest_snapshot_schedule_step,
    default_check_guest_snapshot_schedule_log_directory,
    read_check_guest_snapshot_schedule_options,
    unknown_check_guest_snapshot_schedule_step_message,
};
/// Import the shared stdout writer.
/// What:
///     `CheckGuestSnapshotScheduleStdout` wraps one `Write` sink so the arm step and lifecycle reporter share one
///     ordered output stream.
/// Why:
///     The run creates one over its stdout and hands it to the chosen step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(line);
/// ```
use crate::check_guest_snapshot_schedule_stdout::CheckGuestSnapshotScheduleStdout;
/// Import formatting for the typed failure's display and error traits.
/// What:
///     `std::fmt` lets the failure print `name: message` like a JavaScript error;
///     the sibling `std::io::Error` carries only a message and code.
/// Why:
///     The executable prints failures to stderr in the JavaScript shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error);
/// ```
use std::fmt;
/// Import directory creation with an explicit mode.
/// What:
///     `DirBuilder` creates a folder tree recursively,
///     and `DirBuilderExt::mode` states the permission bits;
///     the sibling `fs::create_dir_all` uses the default mode only.
/// Why:
///     The driver's log folder is created owner-only even when nested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// ```
use std::fs::DirBuilder;
/// Import the standard `Write` trait bound.
/// What:
///     `Write` is the output trait the run writes its finished line and failure through.
/// Why:
///     The run is generic in `Writer: Write` so tests capture its exact output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(line);
/// ```
use std::io::Write;
/// Import the directory-builder extension that states a folder mode.
/// What:
///     `DirBuilderExt` is the trait whose `mode` sets permission bits on a `DirBuilder` before it creates a folder.
/// Why:
///     The log folder helper creates its folder owner-only through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(logDir, { recursive: true, mode: FOLDER_MODE });
/// ```
use std::os::unix::fs::DirBuilderExt;
/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed filesystem path view;
///     the sibling `PathBuf` would own a copy the run does not keep.
/// Why:
///     The caller supplies the wrapper package folder and repository package root paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::Path;

/// What:
///  The failure of one driver run:
///  a backend resolution refusal or a guest step refusal.
///  The enum keeps the two channels apart because their class names differ
///  (`Error` against `GuestDriverError`);
///  the sibling `GuestScriptRefusal` alone would label a backend failure wrongly.
/// Why:
///  The executable prints each refusal's class name and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // guestBackend() throws Error; steps throw GuestDriverError or Error.
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckGuestSnapshotScheduleFailure {
    /// Backend resolution found no backend or an unknown backend word.
    Backend(
        /// The backend choice error whose class name and sentence the failure prints.
        GuestBackendChoiceError,
    ),
    /// A guest step or validation refused with a shared refusal record.
    Guest(
        /// The typed refusal naming the failed step and its sentence.
        GuestScriptRefusal,
    ),
}

/// What:
///     `impl CheckGuestSnapshotScheduleFailure` gives the failure enum its two printed parts:
///     `name` answers the JavaScript error class and `message` answers the refusal sentence.
/// Why:
///     The executable prints `<name>: <message>` and exits one,
///     and both wrapped error kinds expose those parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message;
/// ```
impl CheckGuestSnapshotScheduleFailure {
    /// What:
    ///  The JavaScript class name this failure prints.
    ///  `&str` borrows from the stored refusal.
    /// Why:
    ///  Backend refusals print `Error` and step refusals print their own class.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &str {
        // What: Match the two failure channels to their stored names.
        // Why: A log reader tells a backend failure from a step failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return error.name;
        // ```
        return match self {
            CheckGuestSnapshotScheduleFailure::Backend(error) => error.name(),
            CheckGuestSnapshotScheduleFailure::Guest(refusal) => refusal.name(),
        };
    }

    /// What:
    ///  The refusal sentence this failure carries.
    ///  `&str` borrows from the stored refusal.
    /// Why:
    ///  The executable prints the sentence after its class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        // What: Match the two failure channels to their stored sentences.
        // Why: Both channels own their full sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return error.message;
        // ```
        return match self {
            CheckGuestSnapshotScheduleFailure::Backend(error) => error.message(),
            CheckGuestSnapshotScheduleFailure::Guest(refusal) => refusal.message(),
        };
    }
}

/// What:
///     `impl fmt::Display for CheckGuestSnapshotScheduleFailure` prints the failure as `name: message`,
///     matching JavaScript's error string conversion.
/// Why:
///     A person reads the same error shape as the TypeScript driver printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${error.name}: ${error.message}`;
/// ```
impl fmt::Display for CheckGuestSnapshotScheduleFailure {
    /// What:
    ///  Print the failure as `name: message`,
    ///  matching JavaScript's error string conversion.
    ///  `formatter` is the borrowed formatting sink and the result reports a formatting failure.
    /// Why:
    ///  A person reads the same error shape as the TypeScript driver printed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// `${error.name}: ${error.message}`;
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: Write the class name, colon, space and sentence.
        // Why: The text matches `String(error)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${this.name}: ${this.message}`;
        // ```
        return write!(formatter, "{}: {}", self.name(), self.message());
    }
}

/// What:
///     `impl std::error::Error for CheckGuestSnapshotScheduleFailure` marks the failure enum as a standard library
///     error.
/// Why:
///     Callers can box it as `Box<dyn Error>` or print it through the error trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CheckGuestSnapshotScheduleFailure extends Error {}
/// ```
impl std::error::Error for CheckGuestSnapshotScheduleFailure {}

/// What:
///  Create the log folder recursively with owner-only permission bits.
///  `log_directory` is borrowed for the creation;
///  an absent parent is created with the same mode.
/// Why:
///  The TypeScript driver creates its log folder after validating the step and
///  before any step command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// ```
fn create_log_directory(log_directory: &str) -> Result<(), GuestScriptRefusal> {
    // What: `builder` creates the folder tree with `FOLDER_MODE`.
    // Why: A later step writes its command logs into this folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(logDir, { recursive: true, mode: FOLDER_MODE });
    // ```
    let mut builder: DirBuilder = DirBuilder::new();
    builder.recursive(true);
    builder.mode(FOLDER_MODE);
    // What: Create the folder and map any I/O error to a plain refusal.
    // Why: The caller reports failure rather than panicking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(...); // throws Error on failure
    // ```
    return builder
        .create(log_directory)
        .map_err(|error| return GuestScriptRefusal::plain(error.to_string()));
}

/// What:
///  Run one Sanoid snapshot schedule guest driver step.
///  `argv` is the words after the executable name,
///  `env_word` is the `MVM_BACKEND` value or absent,
///  `cli_package_directory` carries the default `target` folder below it,
///  `package_root` is the repository package root for snapshot copy,
///  `environment` supplies provider record lookup values,
///  `runner` starts every command,
///  `stdout` and `stderr` receive the driver's lines.
/// Why:
///  The executable and tests share one tested path from argv to output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = guestBackend();
/// const chosen = options();
/// const step = steps.get(chosen.step);
/// await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// await step(chosen);
/// ```
pub fn run_check_guest_snapshot_schedule<
    Runner: ProgramRunner,
    Writer: Write,
    ErrorWriter: Write,
>(
    argv: &[String],
    env_word: Option<&str>,
    cli_package_directory: &Path,
    package_root: &Path,
    environment: &CheckGuestSnapshotScheduleEnvironment,
    runner: &mut Runner,
    stdout: &mut Writer,
    stderr: &mut ErrorWriter,
) -> Result<(), CheckGuestSnapshotScheduleFailure> {
    // What: Resolve the backend before reading options or checking the step.
    // Why: The TypeScript driver calls `guestBackend()` at module load.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = guestBackend();
    // ```
    let backend: GuestBackend = check_guest_snapshot_schedule_backend(argv, env_word)
        .map_err(CheckGuestSnapshotScheduleFailure::Backend)?;
    // What: `default_log_dir` is the folder below the wrapper package's target
    // folder.
    // Why: A run that names no `--log-dir` writes logs there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const defaultLogDir = defaultLogDirectory();
    // ```
    let default_log_dir: String =
        default_check_guest_snapshot_schedule_log_directory(cli_package_directory);
    // What: `options` holds the parsed step, name, log folder and keep flag.
    // Why: The step dispatch and chosen guest come from this record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = options();
    // ```
    let options: GuestDriverOptions = read_check_guest_snapshot_schedule_options(
        argv,
        DEFAULT_GUEST_NAME,
        default_log_dir.as_str(),
    );
    // What: Find the step variant, or refuse an unknown step word.
    // Why: Validation happens before any folder is created.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = steps.get(chosen.step);
    // if (step === undefined) throw new GuestDriverError(`unknown step '${chosen.step}'; use ...`);
    // ```
    let step: CheckGuestSnapshotScheduleStep =
        match check_guest_snapshot_schedule_step(options.step.as_str()) {
            Some(found) => found,
            None => {
                let message: String =
                    unknown_check_guest_snapshot_schedule_step_message(options.step.as_str());
                return Err(CheckGuestSnapshotScheduleFailure::Guest(
                    GuestScriptRefusal::guest_driver(message),
                ));
            }
        };
    // What: Create the log folder with owner-only mode after validation.
    // Why: The TypeScript driver awaits mkdir before running the step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
    // ```
    create_log_directory(options.log_dir.as_str())
        .map_err(CheckGuestSnapshotScheduleFailure::Guest)?;
    // What: `context` borrows the backend, package root and environment.
    // Why: Every step takes these same borrowed values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // backend and process.env are module-level values.
    // ```
    let context: CheckGuestSnapshotScheduleRunContext<'_> = CheckGuestSnapshotScheduleRunContext {
        backend: &backend,
        package_root,
        environment,
    };
    // What: `chosen` is the guest name and log folder every step names.
    // Why: The steps take the smaller chosen record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // chosen is the options record itself.
    // ```
    let chosen: GuestChosen = GuestChosen {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    // What: `shared_stdout` lets steps and reporter write one ordered stream.
    // Why: The all step needs both references alive at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.stdout.write(...);
    // ```
    let shared_stdout: CheckGuestSnapshotScheduleStdout<'_, Writer> =
        CheckGuestSnapshotScheduleStdout::new(stdout);
    // What: Dispatch the chosen step and wrap any refusal as a guest failure.
    // Why: The executable and tests print one failure channel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await step(chosen,);
    // ```
    let result: Result<(), GuestScriptRefusal> = match step {
        CheckGuestSnapshotScheduleStep::Create => {
            run_check_guest_snapshot_schedule_create_step(runner, &context, &chosen)
        }
        CheckGuestSnapshotScheduleStep::Prepare => {
            run_check_guest_snapshot_schedule_prepare_step(runner, &context, &chosen)
        }
        CheckGuestSnapshotScheduleStep::Build => {
            run_check_guest_snapshot_schedule_build_step(runner, &context, &chosen)
        }
        CheckGuestSnapshotScheduleStep::Arm => run_check_guest_snapshot_schedule_arm_step(
            runner,
            &context,
            &chosen,
            &shared_stdout,
        ),
        CheckGuestSnapshotScheduleStep::Destroy => {
            run_check_guest_snapshot_schedule_destroy_step(
                runner,
                &context,
                &chosen,
                options.keep_guest,
                &shared_stdout,
            )
        }
        CheckGuestSnapshotScheduleStep::All => run_check_guest_snapshot_schedule_all_step(
            runner,
            &context,
            &chosen,
            options.keep_guest,
            &shared_stdout,
            stderr,
        ),
    };
    return match result {
        Ok(()) => Ok(()),
        Err(refusal) => Err(CheckGuestSnapshotScheduleFailure::Guest(refusal)),
    };
}
