//! Reusable entry point,
//! failure type and log-folder validation of the ZFS doctor driver.

/// Import the doctor driver's default guest name.
/// What:
///     `DEFAULT_GUEST_NAME` is `git-policy-doctor-route`,
///     the guest name used when the command line names none.
/// Why:
///     `run_check_guest_doctor` passes it to the shared option reader as the name default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { defaultGuestName } from './check-guest-doctor-constants.ts';
/// ```
use crate::check_guest_doctor_constants::DEFAULT_GUEST_NAME;
/// Import the borrowed facts every step of one run reads.
/// What:
///     `CheckGuestDoctorRunContext` holds the selected backend,
///     the package root and the host environment record.
/// Why:
///     `run_check_guest_doctor` builds one and hands a borrowed reference to each step it dispatches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckGuestDoctorRunContext } from './check-guest-doctor-context.ts';
/// ```
use crate::check_guest_doctor_context::CheckGuestDoctorRunContext;
/// Import the host environment record of one run.
/// What:
///     `CheckGuestDoctorEnvironment` holds the account home folder and the optional provider record override,
///     and reads a virtual provider's record through them.
/// Why:
///     `run_check_guest_doctor` receives one from its caller and puts it in the run context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckGuestDoctorEnvironment } from './check-guest-doctor-environment.ts';
/// ```
use crate::check_guest_doctor_environment::CheckGuestDoctorEnvironment;
/// Import the whole-run `all` step.
/// What:
///     `run_check_guest_doctor_all_step` runs create,
///     prepare,
///     build,
///     arm and destroy in order through the shared lifecycle and reports the outcome.
/// Why:
///     `run_check_guest_doctor` hands the `all` step word to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCheckGuestDoctorAllStep } from './check-guest-doctor-lifecycle.ts';
/// ```
use crate::check_guest_doctor_lifecycle::run_check_guest_doctor_all_step;
/// Import the option parsing and step validation.
/// What:
///     `CheckGuestDoctorStep` names the six accepted steps;
///     `check_guest_doctor_backend` resolves the backend;
///     `check_guest_doctor_step` maps a step word to its variant;
///     `default_check_guest_doctor_log_directory` builds the default log folder;
///     `read_check_guest_doctor_options` reads the shared flags;
///     and `unknown_check_guest_doctor_step_message` builds the refusal sentence.
/// Why:
///     `run_check_guest_doctor` resolves the backend,
///     reads the options,
///     validates the step and dispatches on its variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkGuestDoctorBackend, checkGuestDoctorStep, defaultCheckGuestDoctorLogDirectory, readCheckGuestDoctorOptions, unknownCheckGuestDoctorStepMessage, type CheckGuestDoctorStep } from './check-guest-doctor-options.ts';
/// ```
use crate::check_guest_doctor_options::{
    CheckGuestDoctorStep,
    check_guest_doctor_backend,
    check_guest_doctor_step,
    default_check_guest_doctor_log_directory,
    read_check_guest_doctor_options,
    unknown_check_guest_doctor_step_message,
};
/// Import the five doctor step functions the single-step dispatch calls.
/// What:
///     The five are create,
///     prepare,
///     build,
///     arm and destroy,
///     each running that step's guest work and answering any refusal.
/// Why:
///     `run_check_guest_doctor` calls one of them for the step word it was given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCheckGuestDoctorArmStep, runCheckGuestDoctorBuildStep, runCheckGuestDoctorCreateStep, runCheckGuestDoctorDestroyStep, runCheckGuestDoctorPrepareStep } from './check-guest-doctor-steps.ts';
/// ```
use crate::check_guest_doctor_steps::{
    run_check_guest_doctor_arm_step,
    run_check_guest_doctor_build_step,
    run_check_guest_doctor_create_step,
    run_check_guest_doctor_destroy_step,
    run_check_guest_doctor_prepare_step,
};
/// Import the shared standard-output writer this driver prints through.
/// What:
///     `CheckGuestDoctorStdout` wraps one mutable writer so several `&self` callers can write whole texts to it,
///     keeping the first write refusal.
/// Why:
///     `run_check_guest_doctor` wraps its stdout in it once and hands it to the reporter and the steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckGuestDoctorStdout } from './check-guest-doctor-stdout.ts';
/// ```
use crate::check_guest_doctor_stdout::CheckGuestDoctorStdout;
/// Import the shared construction of the production runner from an inherited environment.
/// What:
///     `supervisor_runner_from_inherited_environment(pairs)` builds a `SupervisorProgramRunner` from the process
///     environment the executable inherited.
/// Why:
///     The doctor driver receives that environment as records and builds its real runner from them rather than reading
///     the process itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { supervisorRunnerFromInheritedEnvironment } from './guest-check-home.ts';
/// ```
use crate::guest_check_home::supervisor_runner_from_inherited_environment;
/// Import the production runner type.
/// What:
///     `SupervisorProgramRunner` is the `ProgramRunner` implementation that starts each command as a supervised process
///     in its own group and captures its streams.
/// Why:
///     `run_check_guest_doctor` holds one as its runner for all steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SupervisorProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
/// Import the resolved guest backend record.
/// What:
///     `GuestBackend` names the backend,
///     its `mvm` argument words and its hostname rule.
/// Why:
///     The resolved backend is stored in a local and put in the run context every step reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the shared backend-choice error type.
/// What:
///     `GuestBackendChoiceError` carries the error class name and sentence of a backend refusal.
/// Why:
///     `CheckGuestDoctorFailure::Backend` wraps one so a refused `--backend` carries the shared name and words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackendChoiceError } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend_resolution::GuestBackendChoiceError;
/// Import the mode a log folder is created with.
/// What:
///     `FOLDER_MODE` is the octal permission mode `0o700` a folder the driver creates receives.
/// Why:
///     `create_log_directory` sets the log folder to it so the run's logs stay closed to other accounts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_MODE } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
/// Import the shared parsed option record.
/// What:
///     `GuestDriverOptions` holds the parsed step word,
///     guest name,
///     log folder and `--keep-guest` flag with defaults applied.
/// Why:
///     `run_check_guest_doctor` reads one from the command line and dispatches on its step and name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestDriverOptions } from './mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder,
///     the values every step names its guest and logs by.
/// Why:
///     `run_check_guest_doctor` builds one from the parsed options for every step it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the typed refusal every guest helper returns.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     The failure type's `Guest` variant wraps one,
///     and the runner construction and unknown-step refusal both answer it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error("unknown step no-such-step; give create, prepare, build, arm, destroy or all");
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers each guest name whose shared folder was already made,
///     so the build and arm steps do not prepare it twice.
/// Why:
///     `run_check_guest_doctor` makes one and hands it to the build and arm steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the formatting trait and its formatter.
/// What:
///     `fmt` is the standard library's display-formatting trait,
///     whose `fmt` method receives a `Formatter` and writes the text into it;
///     implementing it is what lets `{}` print a value.
/// Why:
///     The failure type implements it so its class name and sentence print as one `name: message` line,
///     as the TypeScript error's own string does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error); // `${error.name}: ${error.message}`
/// ```
use std::fmt;
/// Import the directory builder the log folder is made with.
/// What:
///     `DirBuilder` creates a folder and any missing parents,
///     with its options set before creation;
///     the sibling `create_dir_all` takes no mode.
/// Why:
///     `create_log_directory` needs the recursive flag and the owner-only mode,
///     which only `DirBuilder` takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(path, { recursive: true, mode: 0o700 });
/// ```
use std::fs::DirBuilder;
/// Import the shared output trait the two writers are bound by.
/// What:
///     `Write` is the standard library trait a byte sink implements (`write_all`,
/// `flush`);
///     `stdout` and `stderr` are its usual implementations,
///     and `Vec<u8>` in tests is another.
/// Why:
///     `run_check_guest_doctor` is generic over its stdout and stderr writers,
///     so tests pass in-memory buffers and read back the lines a run would print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Write { writeAll(bytes: Uint8Array): void }
/// ```
use std::io::Write;
/// Import the Unix extension trait that states a directory builder's permission bits.
/// What:
///     `DirBuilderExt` is the trait whose `mode` sets the permission bits on a `DirBuilder` before it creates a folder.
/// Why:
///     `create_log_directory` calls `builder.mode(FOLDER_MODE)`,
///     which does not compile unless this trait is in scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(path, { recursive: true, mode: 0o700 });
/// ```
use std::os::unix::fs::DirBuilderExt;
/// Import the borrowed path type of the CLI package folder and the repository package root.
/// What:
///     `Path` is a borrowed filesystem path,
///     whose owned sibling is `PathBuf`;
///     the driver borrows both folders from its caller.
/// Why:
///     `run_check_guest_doctor` only reads the two folders to build the default log path and the snapshot,
///     so it borrows them for the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathLike } from 'node:fs';
/// ```
use std::path::Path;

/// The failure of one run:
/// backend resolution or a guest step.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckGuestDoctorFailure {
    /// Backend resolution refused the word or its absence.
    Backend(
        /// The shared backend-choice error whose class name and sentence the failure prints.
        GuestBackendChoiceError,
    ),
    /// A validation,
    /// folder or guest step refused.
    Guest(
        /// The typed refusal a guest step,
        /// runner construction or validation returned.
        GuestScriptRefusal,
    ),
}

/// What:
///     `impl CheckGuestDoctorFailure` gives the failure type its two printed parts:
///     `name` answers the JavaScript error
///     class (`GuestDriverError` or `Error`) and `message` answers the refusal sentence.
/// Why:
///     The failure can be either a backend-choice error or a guest refusal,
///     and both expose those two parts so a caller prints one line without matching again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message;
/// ```
impl CheckGuestDoctorFailure {
    /// The JavaScript error class name this failure prints.
    pub fn name(&self) -> &str {
        return match self {
            CheckGuestDoctorFailure::Backend(error) => error.name(),
            CheckGuestDoctorFailure::Guest(refusal) => refusal.name(),
        };
    }

    /// The refusal sentence this failure carries.
    pub fn message(&self) -> &str {
        return match self {
            CheckGuestDoctorFailure::Backend(error) => error.message(),
            CheckGuestDoctorFailure::Guest(refusal) => refusal.message(),
        };
    }
}

/// What:
///     `impl fmt::Display for CheckGuestDoctorFailure` prints the failure as `<class>: <sentence>`.
/// Why:
///     The TypeScript error's own string is its class name and sentence joined that way,
///     and the ported tests compare the printed text with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${error.name}: ${error.message}`;
/// ```
impl fmt::Display for CheckGuestDoctorFailure {
    /// What:
    ///     `fn fmt` writes `self.name()` and `self.message()` into the formatter separated by `: `.
    /// Why:
    ///     This gives the failure its display text,
    ///     which the driver's standard error lines carry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return `${self.name()}: ${self.message()}`;
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "{}: {}", self.name(), self.message());
    }
}

/// What:
///     `impl std::error::Error for CheckGuestDoctorFailure` marks the failure type as a standard error.
/// Why:
///     That lets a caller hold it as `Box<dyn Error>` or use `?` where a standard error is expected,
///     which the binary's entry point needs to return it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Error.captureStackTrace(error);
/// ```
impl std::error::Error for CheckGuestDoctorFailure {}

/// Create the log folder recursively with owner-only mode.
fn create_log_directory(log_directory: &str) -> Result<(), GuestScriptRefusal> {
    let mut builder: DirBuilder = DirBuilder::new();
    builder.recursive(true);
    builder.mode(FOLDER_MODE);
    return builder
        .create(log_directory)
        .map_err(|error| return GuestScriptRefusal::plain(error.to_string()));
}

/// Run one ZFS doctor driver step from argv and the inherited environment.
pub fn run_check_guest_doctor<
    Writer: Write,
    ErrorWriter: Write,
>(
    argv: &[String],
    env_word: Option<&str>,
    cli_package_directory: &Path,
    package_root: &Path,
    environment: &CheckGuestDoctorEnvironment,
    inherited_environment: &[(String, String)],
    stdout: &mut Writer,
    stderr: &mut ErrorWriter,
) -> Result<(), CheckGuestDoctorFailure> {
    let backend: GuestBackend = check_guest_doctor_backend(argv, env_word)
        .map_err(CheckGuestDoctorFailure::Backend)?;
    let default_log_dir: String =
        default_check_guest_doctor_log_directory(cli_package_directory);
    let options: GuestDriverOptions = read_check_guest_doctor_options(
        argv,
        DEFAULT_GUEST_NAME,
        default_log_dir.as_str(),
    );
    create_log_directory(options.log_dir.as_str())
        .map_err(CheckGuestDoctorFailure::Guest)?;
    let step: CheckGuestDoctorStep =
        match check_guest_doctor_step(options.step.as_str()) {
            Some(found) => found,
            None => {
                let message: String =
                    unknown_check_guest_doctor_step_message(options.step.as_str());
                return Err(CheckGuestDoctorFailure::Guest(
                    GuestScriptRefusal::plain(message),
                ));
            }
        };
    let context: CheckGuestDoctorRunContext<'_> = CheckGuestDoctorRunContext {
        backend: &backend,
        package_root,
        environment,
    };
    let chosen: GuestChosen = GuestChosen {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    let shared_stdout: CheckGuestDoctorStdout<'_, Writer> =
        CheckGuestDoctorStdout::new(stdout);
    if step == CheckGuestDoctorStep::Destroy && options.keep_guest {
        let kept_line: String = format!("kept {}\n", chosen.name);
        return shared_stdout
            .write_text(kept_line.as_str())
            .map_err(CheckGuestDoctorFailure::Guest);
    }
    let mut runner: SupervisorProgramRunner =
        supervisor_runner_from_inherited_environment(inherited_environment)
            .map_err(CheckGuestDoctorFailure::Guest)?;
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let result: Result<(), GuestScriptRefusal> = match step {
        CheckGuestDoctorStep::Create => {
            run_check_guest_doctor_create_step(&mut runner, &context, &chosen)
        }
        CheckGuestDoctorStep::Prepare => {
            run_check_guest_doctor_prepare_step(&mut runner, &context, &chosen)
        }
        CheckGuestDoctorStep::Build => run_check_guest_doctor_build_step(
            &mut runner,
            &mut prepared,
            &context,
            &chosen,
        ),
        CheckGuestDoctorStep::Arm => run_check_guest_doctor_arm_step(
            &mut runner,
            &mut prepared,
            &context,
            &chosen,
            &shared_stdout,
        ),
        CheckGuestDoctorStep::Destroy => run_check_guest_doctor_destroy_step(
            &mut runner,
            &context,
            &chosen,
            false,
            &shared_stdout,
        ),
        CheckGuestDoctorStep::All => run_check_guest_doctor_all_step(
            &mut runner,
            &mut prepared,
            &context,
            &chosen,
            options.keep_guest,
            &shared_stdout,
            stderr,
        ),
    };
    return match result {
        Ok(()) => Ok(()),
        Err(refusal) => Err(CheckGuestDoctorFailure::Guest(refusal)),
    };
}
