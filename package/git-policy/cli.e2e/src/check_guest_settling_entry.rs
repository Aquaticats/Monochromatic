//! What:
//!  The reusable entry point of the settling-command guest driver:
//!  resolve the backend,
//!  parse the shared options,
//!  make the log folder and dispatch
//!  one step.
//! Why:
//!  The TypeScript driver resolves its backend before reading options,
//!  refuses an unknown step before making the log directory and then dispatches
//!  the step;
//!  the Rust entry keeps that order over typed records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const backend = guestBackend();
//! const runOptions = options();
//! const step = steps.get(runOptions.step);
//! if (step === undefined) throw new GuestDriverError(...);
//! await mkdir(runOptions.logDir, { recursive: true, mode: FOLDER_MODE });
//! await step(runOptions);
//! ```

/// Import the shared guest backend resolution and refusal.
/// What:
///     `resolve_guest_backend` resolves `--backend` then `MVM_BACKEND` and
///     returns the typed refusal.
/// Why:
///     A run that names no backend refuses before any step or folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = guestBackend();
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_backend_resolution::{
    GuestBackendChoiceError,
    resolve_guest_backend,
};

/// Import the shared bounds and guest models.
/// What:
///     `FOLDER_MODE` is the owner-only folder mode;
/// `GuestChosen` names the
///     guest and log folder;
/// `GuestScriptRefusal` carries step refusals.
/// Why:
///     The entry creates the folder with the shared mode and dispatches the
///     shared typed records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_MODE } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;

/// Import the shared recipe host command.
/// What:
///     `recipe` runs one create,
/// prepare or destroy recipe step.
/// Why:
///     The three recipe steps dispatch through one helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recipe } from './mvm-guest-host-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::recipe;

/// Import this driver's command,
/// backend,
/// environment,
/// run and lifecycle records.
/// What:
///     They own options,
/// backend words,
/// the typed environment,
/// the run step
///     and the whole-run step set.
/// Why:
///     The entry composes the driver's own modules with the shared helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_*.ts'
/// ```
use crate::check_guest_settling_backend::{
    CheckGuestSettlingBackend,
    check_guest_settling_backend,
};
use crate::check_guest_settling_command::{
    CheckGuestSettlingCommand,
    CheckGuestSettlingOptions,
    CheckGuestSettlingStep,
    check_guest_settling_options,
    check_guest_settling_step,
    default_log_directory,
    recipe_extra_arguments,
};
use crate::check_guest_settling_environment::CheckGuestSettlingEnvironment;
use crate::check_guest_settling_lifecycle::run_whole_settling;
use crate::check_guest_settling_run::run_settling_command;

/// Import filesystem calls for the log folder.
/// What:
///     `create_dir_all`,
/// `metadata`,
/// `set_permissions` and `Permissions` create
///     the folder and give a newly created one owner-only permissions.
/// Why:
///     TypeScript's recursive mkdir applies `FOLDER_MODE` to the created folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(runOptions.logDir, { recursive: true, mode: FOLDER_MODE });
/// ```
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One refusal of the driver's entry:
///  backend resolution or a step refusal.
///  Each variant keeps the existing typed error class and sentence.
/// Why:
///  The binary prints `<name>: <message>` and exits one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// unknown = Error | GuestDriverError;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckGuestSettlingFailure {
    /// Backend resolution refused before options or step work.
    Backend(GuestBackendChoiceError),
    /// A guest driver step or held folder refused.
    Guest(GuestScriptRefusal),
}

impl CheckGuestSettlingFailure {
    /// The error class name of this failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &str {
        // Read the class name from the wrapped typed error.
        // Why: Logs and CLI stderr print the error class before the message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.error.name;
        // ```
        return match self {
            CheckGuestSettlingFailure::Backend(error) => error.name(),
            CheckGuestSettlingFailure::Guest(error) => error.name(),
        };
    }

    /// The refusal sentence of this failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> String {
        // Copy the sentence out of the wrapped typed error.
        // Why: The CLI stderr line and fixture comparisons read the sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.error.message;
        // ```
        return match self {
            CheckGuestSettlingFailure::Backend(error) => error.message().to_owned(),
            CheckGuestSettlingFailure::Guest(error) => error.message().to_owned(),
        };
    }

    /// The one stderr line the binary prints for this failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// `${error.name}: ${error.message}`;
    /// ```
    pub fn error_line(&self) -> String {
        // Join class name, colon, space and sentence.
        // Why: Node prints an uncaught Error as that one line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${this.name()}: ${this.message()}`;
        // ```
        return format!("{}: {}", self.name(), self.message());
    }
}

/// Turn a manifest directory into the repository's `package` folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '../..');
/// ```
pub fn package_root_from_manifest_dir(manifest_dir: &Path) -> PathBuf {
    // Climb from package/git-policy/cli.e2e to package.
    // Why: The driver's default folder and snapshot root sit below package.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolve(manifestDir, '..', '..');
    // ```
    let mut root: PathBuf = manifest_dir.to_path_buf();
    if let Some(parent) = root.parent() {
        root = parent.to_path_buf();
    }
    if let Some(parent) = root.parent() {
        root = parent.to_path_buf();
    }
    return root;
}

/// Create the log folder with owner-only permissions when it is new.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(logDir, { recursive: true, mode: FOLDER_MODE });
/// ```
fn ensure_log_directory(path: &Path) -> Result<(), GuestScriptRefusal> {
    // Leave an existing directory's permissions alone, as recursive mkdir does.
    // Why: A run may share an existing folder it was given.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (existsSync(path) && statSync(path).isDirectory()) return;
    // ```
    match std::fs::metadata(path) {
        Ok(metadata) => {
            if metadata.is_dir() {
                return Ok(());
            }
            return Err(GuestScriptRefusal::plain(format!(
                "the log path {} exists and is not a directory",
                path.to_string_lossy()
            )));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
    }
    // Create the missing folder and give it the shared owner-only mode.
    // Why: A new log folder holds the guest's own output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(path, { recursive: true, mode: FOLDER_MODE });
    // ```
    if let Err(error) = std::fs::create_dir_all(path) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    if let Err(error) = std::fs::set_permissions(
        path,
        std::fs::Permissions::from_mode(FOLDER_MODE),
    ) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    return Ok(());
}

/// Run one parsed settling-command driver command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = guestBackend();
/// const runOptions = options();
/// const step = steps.get(runOptions.step);
/// if (step === undefined) throw new GuestDriverError(...);
/// await mkdir(runOptions.logDir, { recursive: true, mode: FOLDER_MODE });
/// await step(runOptions);
/// ```
pub fn run_check_guest_settling<Runner: ProgramRunner, Reporter: GuestRunReporter>(
    command: &CheckGuestSettlingCommand,
    environment: &CheckGuestSettlingEnvironment,
    package_root: &Path,
    runner: &mut Runner,
    reporter: &mut Reporter,
) -> Result<(), CheckGuestSettlingFailure> {
    // Resolve the backend before options or step validation.
    // Why: The TypeScript module resolves its backend at import time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = guestBackend();
    // ```
    let backend: GuestBackend = match resolve_guest_backend(
        command.backend.as_deref(),
        environment.backend_word.as_deref(),
    ) {
        Ok(resolved) => resolved,
        Err(error) => return Err(CheckGuestSettlingFailure::Backend(error)),
    };
    // Read the options with the package's default log folder.
    // Why: Absent flags take the driver's own defaults.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runOptions = options();
    // ```
    let default_log_dir: PathBuf = default_log_directory(package_root);
    let options: CheckGuestSettlingOptions =
        check_guest_settling_options(command, default_log_dir.as_path());
    // Validate the step word before making the log folder.
    // Why: An unknown step refuses without creating any host folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = steps.get(runOptions.step);
    // if (step === undefined) throw new GuestDriverError(...);
    // ```
    let step: CheckGuestSettlingStep =
        match check_guest_settling_step(options.driver.step.as_str()) {
            Ok(validated) => validated,
            Err(error) => return Err(CheckGuestSettlingFailure::Guest(error)),
        };
    // Make the log folder before any step runs.
    // Why: Every step writes its host logs inside this folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(runOptions.logDir, { recursive: true, mode: FOLDER_MODE });
    // ```
    if let Err(error) =
        ensure_log_directory(Path::new(options.driver.log_dir.as_str()))
    {
        return Err(CheckGuestSettlingFailure::Guest(error));
    }
    // Build the chosen guest and backend words.
    // Why: Every step names the same guest and uses the same backend words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = { name: runOptions.name, logDir: runOptions.logDir };
    // const backendRecord = backendWordsWithProvider(backend, chosen.name);
    // ```
    let chosen: GuestChosen = GuestChosen {
        name: options.driver.name.clone(),
        log_dir: options.driver.log_dir.clone(),
    };
    let backend_record: CheckGuestSettlingBackend =
        check_guest_settling_backend(&backend, chosen.name.as_str(), environment);
    let facts: GuestFacts = GuestFacts {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
    let extra_arguments: Vec<String> = recipe_extra_arguments(&options);
    let mut prepared: PreparedGuests = PreparedGuests::new();
    // Dispatch the validated step.
    // Why: Each step shares one prepared-folder state and the injected runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await step(runOptions);
    // ```
    let outcome: Result<(), GuestScriptRefusal> = match step {
        CheckGuestSettlingStep::Create => {
            recipe(runner, &facts, "create", &extra_arguments, &backend)
        }
        CheckGuestSettlingStep::Prepare => {
            recipe(runner, &facts, "prepare", &extra_arguments, &backend)
        }
        CheckGuestSettlingStep::Destroy => {
            recipe(runner, &facts, "destroy", &extra_arguments, &backend)
        }
        CheckGuestSettlingStep::Run => run_settling_command(
            runner,
            &backend,
            &backend_record,
            &chosen,
            package_root,
            &mut prepared,
        ),
        CheckGuestSettlingStep::All => run_whole_settling(
            runner,
            &backend,
            &backend_record,
            &chosen,
            package_root,
            options.driver.keep_guest,
            &extra_arguments,
            reporter,
        ),
    };
    return outcome.map_err(CheckGuestSettlingFailure::Guest);
}
