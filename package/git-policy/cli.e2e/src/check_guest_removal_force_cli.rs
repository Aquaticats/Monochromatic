//! What:
//!  The removal-force guest driver's CLI dispatch:
//!  environment defaults,
//!  option and backend resolution,
//!  step validation,
//!  log-folder creation and step execution.
//! Why:
//!  It preserves the TypeScript driver's validation order and folder behavior
//!  while keeping the runner and reporter injectable for tests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const backend = guestBackend();
//! const runOptions = options();
//! if (!steps.has(runOptions.step)) throw new GuestDriverError(...);
//! await mkdir(runOptions.logDir, { recursive: true, mode: FOLDER_MODE });
//! await steps.get(runOptions.step)(runOptions);
//! ```

/// Import the parsed command and its parser.
/// What:
///     `RemovalForceCommand` holds clap's fields and `parse_removal_force_command` returns clap's grammar result.
/// Why:
///     The CLI caller entry parses argument words into the typed command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const argv = process.argv.slice(2);
/// ```
use crate::check_guest_removal_force_command::{
    RemovalForceCommand,
    parse_removal_force_command,
};

/// Import the resolved options types.
/// What:
///     `ResolvedRemovalForceOptions` carries the options and backend and
///     `resolve_removal_force_options` validates them in the captured order.
/// Why:
///     Dispatch reads the resolved record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { options, backend } = resolve();
/// ```
use crate::check_guest_removal_force_options::{
    ResolvedRemovalForceOptions,
    resolve_removal_force_options,
};

/// Import the reusable run context.
/// What:
///     `RemovalForceRun` owns the driver's steps over one injected runner.
/// Why:
///     The CLI creates it and dispatches to its build,
///     arm,
///     recipe and all methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = runOptions;
/// await build({ chosen });
/// ```
use crate::check_guest_removal_force_steps::RemovalForceRun;

/// Import the backend record and provider-record helpers.
/// What:
///     `GuestBackendKind` selects the virtual provider check,
///     `provider_records_folder` builds the record folder and
///     `recorded_provider_of` reads one record (siblings are the backend tables and resolution helpers).
/// Why:
///     The arm script's guest name uses the recorded virtual provider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { providerRecordsFolder, recordedProviderOf } from '../bin/mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackendKind,
    provider_records_folder,
    recorded_provider_of,
};

/// Import the shared folder mode constant.
/// What:
///     `FOLDER_MODE` is the owner-only directory mode `0o700` (siblings
///     `LOG_FILE_MODE` is the file mode and timeout bounds are numbers).
/// Why:
///     The driver creates its log folder with this mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_MODE } from '../bin/mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;

/// Import the shared guest CLI hook that builds backend words.
/// What:
///     `execution_backend_words_with_provider` converts the full backend and
///     a virtual provider word into the smaller script-helper record
///     (sibling `execution_backend_words_of` leaves the provider empty).
/// Why:
///     Script helpers need the backend words with the recorded hostname rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // backend record used directly by guest scripts
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::execution_backend_words_with_provider;

/// Import the injectable program runner trait.
/// What:
///     `ProgramRunner` is the one execution seam shared by every guest helper
///     (sibling `SupervisorProgramRunner` is its production implementation).
/// Why:
///     The reusable CLI accepts any runner so tests use inert stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn(program, argumentWords, { env })
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;

/// Import the whole-run reporter trait.
/// What:
///     `GuestRunReporter` receives kept-guest and destruction-failure lines
///     (sibling `TerminalGuestRunReporter` prints them).
/// Why:
///     Tests record those lines without writing the process streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(...); console.error(...);
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;

/// Import the backend words record type.
/// What:
///     `GuestScriptBackendWords` carries the words and hostname rule the script helpers read.
/// Why:
///     The run context stores one converted record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // backend.hostnameOf, mvmArgumentWords, rootWords
/// ```
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;

/// Import the shared refusal record.
/// What:
///     `GuestScriptRefusal` carries the TypeScript error class name and sentence.
/// Why:
///     Every CLI validation and step failure returns that refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError(message);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Import filesystem creation and mode types.
/// What:
///     `fs::DirBuilder`,
/// `DirBuilderExt::mode` and `PermissionsExt` create
///     and document owner-only directories (siblings `fs::create_dir_all` would not state the mode explicitly).
/// Why:
///     The driver creates the log folder with the captured `0700` mode while
///     leaving an existing folder's mode unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir } from 'node:fs/promises';
/// await mkdir(logDir, { recursive: true, mode: 0o700 });
/// ```
use std::fs;
/// Import the Unix extension trait that states a directory builder's permission bits.
/// What:
///     `DirBuilderExt` is the trait whose `mode` sets the permission bits on a `DirBuilder` before it creates a folder.
/// Why:
///     The driver's log folder builder calls `builder.mode(FOLDER_MODE)`,
///     which does not compile unless this trait is in scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(logDir, { recursive: true, mode: 0o700 });
/// ```
use std::os::unix::fs::DirBuilderExt;
/// Import the Unix extension trait that turns an integer into permission bits.
/// What:
///     `PermissionsExt` is the trait whose `from_mode` makes a `Permissions` value from an octal mode number.
/// Why:
///     The log-folder code calls `Permissions::from_mode(FOLDER_MODE)` on a folder it just created,
///     which does not compile unless this trait is in scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await chmod(logDir, 0o700);
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import `Path` and `PathBuf` for environment and snapshot paths.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one (siblings `String` would lose path handling).
/// Why:
///     The provider record folder and snapshot package root are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The environment values a removal-force run reads:
///  the `MVM_BACKEND` word,
///  the home folder for provider records and the provider record folder override.
///  All fields own optional or defaulted text because the process environment
///  is read once (siblings `&str` would borrow temporary environment strings).
/// Why:
///  The CLI takes the environment as a value so tests replay captured cases without changing process-wide variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env = { MVM_BACKEND: process.env.MVM_BACKEND, home: homedir(), records: process.env.MVM_PROVIDER_RECORDS_DIR };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RemovalForceCliEnvironment {
    /// What:
    ///  The `MVM_BACKEND` value,
    ///  absent when the variable is absent;
    ///  `Option<String>` keeps absence distinct from an empty value.
    /// Why:
    ///  Backend resolution falls through to this value when `--backend` is absent or empty.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// env.MVM_BACKEND
    /// ```
    pub mvm_backend: Option<String>,
    /// What:
    ///  The home folder used when the provider record folder is not overridden.
    /// Why:
    ///  The default record folder lives below the account's home.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// homedir()
    /// ```
    pub home: String,
    /// What:
    ///  The `MVM_PROVIDER_RECORDS_DIR` override,
    ///  absent when the variable is absent.
    /// Why:
    ///  A test or caller can move the virtual provider record folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.env.MVM_PROVIDER_RECORDS_DIR
    /// ```
    pub provider_records_override: Option<String>,
}

/// What:
///     `impl RemovalForceCliEnvironment` gives the environment record its process reader:
///     `from_process` reads `MVM_BACKEND`,
///     the account home and `MVM_PROVIDER_RECORDS_DIR` once so no later call touches process-wide state.
/// Why:
///     The binary reads those three values once and hands the record to option resolution,
///     so a test supplies its own values without changing the process environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RemovalForceCliEnvironment { static fromProcess() {} }
/// ```
impl RemovalForceCliEnvironment {
    /// Read the three process environment values once.
    pub fn from_process() -> Self {
        // What: Read MVM_BACKEND, preserving absence and empty text.
        // Why: Backend resolution distinguishes an absent word from a set
        // empty one only by falling through the same way.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mvmBackend = process.env.MVM_BACKEND;
        // ```
        let mvm_backend: Option<String> = std::env::var("MVM_BACKEND").ok();
        // What: Read HOME as text, with `/` when it is absent or non-UTF-8.
        // Why: The provider record folder needs a home path without failing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const home = homedir();
        // ```
        let home: String = match std::env::var_os("HOME") {
            Some(value) => value.to_string_lossy().into_owned(),
            None => String::from("/"),
        };
        // What: Read the provider record override when it is set.
        // Why: An override moves the record folder the virtual provider uses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const override = process.env.MVM_PROVIDER_RECORDS_DIR;
        // ```
        let provider_records_override: Option<String> =
            std::env::var("MVM_PROVIDER_RECORDS_DIR").ok();
        return Self {
            mvm_backend,
            home,
            provider_records_override,
        };
    }
}

/// What:
///  The six step words the driver dispatches to,
///  kept as a closed enum so an unknown word is refused before the log folder
///  is made while every known step has one dispatch arm.
/// Why:
///  A typed step removes the duplicated string list from validation and dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = new Map([['create', ...], ['prepare', ...], ['build', ...], ['arm', ...], ['destroy', ...], ['all', ...]]);
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RemovalForceStep {
    /// What:
    /// The recipe's create step.
    /// Why:
    /// It makes the throwaway guest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'create'
    /// ```
    Create,
    /// What:
    /// The recipe's prepare step.
    /// Why:
    /// It installs the guest's OpenZFS and Rust toolchain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'prepare'
    /// ```
    Prepare,
    /// What:
    /// The crate build step.
    /// Why:
    /// It pushes the snapshot and builds inside the guest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'build'
    /// ```
    Build,
    /// What:
    /// The arm run step.
    /// Why:
    /// It starts the arm script and requires its markers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'arm'
    /// ```
    Arm,
    /// What:
    /// The recipe's destroy step.
    /// Why:
    /// It removes the throwaway guest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'destroy'
    /// ```
    Destroy,
    /// What:
    /// The whole create-prepare-work-destroy run.
    /// Why:
    /// It runs the driver's own work inside the shared lifecycle.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'all'
    /// ```
    All,
}

/// What:
///     `impl RemovalForceStep` gives the step enum its lookup `of(word)`,
///     which maps one command word to its variant or answers `None` for any other word.
/// Why:
///     The CLI dispatch refuses a word outside the driver's steps before it makes the log folder or resolves `--arms`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = steps[word];
/// ```
impl RemovalForceStep {
    /// What:
    ///  Read one step word into its closed enum,
    ///  or `None` when the word names no driver step.
    ///  The word is borrowed for the comparison (sibling owned `String` would allocate for one lookup).
    /// Why:
    ///  An unknown word earns the captured refusal naming all six words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const step = steps.get(runOptions.step);
    /// if (step === undefined) throw new GuestDriverError(...);
    /// ```
    pub fn from_word(word: &str) -> Option<RemovalForceStep> {
        return match word {
            "create" => Some(RemovalForceStep::Create),
            "prepare" => Some(RemovalForceStep::Prepare),
            "build" => Some(RemovalForceStep::Build),
            "arm" => Some(RemovalForceStep::Arm),
            "destroy" => Some(RemovalForceStep::Destroy),
            "all" => Some(RemovalForceStep::All),
            _ => None,
        };
    }
}

/// What:
///  Create the host log folder recursively with the captured owner-only mode,
///  leaving an existing folder's mode unchanged.
///  `log_dir` is borrowed and the result reports any filesystem refusal.
/// Why:
///  The TypeScript driver creates `--log-dir` before any step and leaves an existing folder as it found it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(logDir, { recursive: true, mode: FOLDER_MODE });
/// ```
fn create_log_directory(log_dir: &str) -> Result<(), GuestScriptRefusal> {
    let path: &Path = Path::new(log_dir);
    if path.exists() {
        // What: Keep an existing folder's mode as it stands.
        // Why: Recursive mkdir over an existing directory changes nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // mkdir recursive leaves the existing folder untouched
        // ```
        if path.is_dir() {
            return Ok(());
        }
        return Err(GuestScriptRefusal::plain(format!(
            "EEXIST: file already exists, mkdir '{log_dir}'"
        )));
    }
    // What: Collect the missing path components from the leaf upward.
    // Why: Each missing folder is created with the driver's stated mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const missing = [];
    // while (!exists(current)) { missing.push(current); current = parent(current); }
    // ```
    let mut missing: Vec<&Path> = Vec::new();
    let mut current: &Path = path;
    while !current.exists() {
        missing.push(current);
        match current.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => {
                current = parent;
            }
            _ => break,
        }
    }
    // What: Create each missing folder from its highest ancestor down.
    // Why: A child's parent must exist before the child is made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const folder of missing.reverse()) await mkdir(folder, { mode: 0o700 });
    // ```
    for directory in missing.iter().rev() {
        let mut builder: fs::DirBuilder = fs::DirBuilder::new();
        builder.mode(FOLDER_MODE);
        if let Err(error) = builder.create(directory) {
            return Err(GuestScriptRefusal::plain(error.to_string()));
        }
        if let Err(error) = fs::set_permissions(directory, fs::Permissions::from_mode(FOLDER_MODE))
        {
            return Err(GuestScriptRefusal::plain(error.to_string()));
        }
    }
    return Ok(());
}

/// What:
///  Read the virtual provider record for the guest name when the backend is the virtual provider.
///  `backend` is the full record and `environment` supplies home and override;
///  the result owns the provider word or empty text.
/// Why:
///  A libvirt machine made by `local-beam-gcloud` answers the run's name,
///  while cloud providers answer `mvm-<name>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const provider = backend.kind === 'local-beam-gcloud' ? recordedProviderOf({ name }) : '';
/// ```
fn virtual_provider_word(
    backend: &git_policy_cli_container_tests::guest_options_backend::GuestBackend,
    name: &str,
    environment: &RemovalForceCliEnvironment,
) -> String {
    if backend.kind != GuestBackendKind::LocalBeamGcloud {
        return String::new();
    }
    // What: Resolve the provider record folder from home and the override.
    // Why: `mvm` writes its virtual provider record in that folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = providerRecordsFolder();
    // ```
    let home: &Path = Path::new(environment.home.as_str());
    let folder: PathBuf =
        provider_records_folder(home, environment.provider_records_override.as_deref());
    // What: Read the concrete provider word from the guest's record.
    // Why: The hostname rule depends on which provider made the machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return recordedProviderOf({ name, recordsDirectory: folder });
    // ```
    return recorded_provider_of(name, folder.as_path());
}

/// What:
///  Run one parsed removal-force command through one injected runner and reporter.
///  `command` and `environment` are borrowed inputs,
///  defaults are borrowed text,
///  and the runner and reporter are mutable because each collects calls and
///  lines for the caller to inspect afterwards.
/// Why:
///  The reusable CLI preserves every validation order and step outcome without
///  owning process-wide state or starting real programs in tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runRemovalForceCommand(command, environment, defaults, runner, reporter): Promise<void>
/// ```
pub fn run_removal_force_command<Runner: ProgramRunner, Reporter: GuestRunReporter>(
    command: &RemovalForceCommand,
    environment: &RemovalForceCliEnvironment,
    default_name: &str,
    default_log_dir: &str,
    package_root: &Path,
    runner: &mut Runner,
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal> {
    // What: Resolve backend first and then validate selected arms.
    // Why: The TypeScript top-level order refuses a backend error before an
    // unknown arm or step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = guestBackend();
    // const runOptions = options();
    // ```
    let resolved: ResolvedRemovalForceOptions = resolve_removal_force_options(
        command,
        default_name,
        default_log_dir,
        environment.mvm_backend.as_deref(),
    )?;
    // What: Read the step word before moving the options into the run.
    // Why: Dispatch and the unknown-step sentence use this exact text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stepWord = runOptions.step;
    // ```
    let step_word: String = resolved.options.step.clone();
    // What: Look the step word up in the closed step enum.
    // Why: An unknown word refuses before the log folder exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = steps.get(runOptions.step);
    // if (step === undefined) throw new GuestDriverError(`unknown step '${runOptions.step}'; use create, prepare, build, arm, destroy, all`);
    // ```
    let step: RemovalForceStep = match RemovalForceStep::from_word(step_word.as_str()) {
        Some(found) => found,
        None => {
            return Err(GuestScriptRefusal::guest_driver(format!(
                "unknown step '{step_word}'; use create, prepare, build, arm, destroy, all"
            )));
        }
    };
    // What: Create the host log folder before the step runs.
    // Why: Every step writes logs into this folder;
    // an unknown step made none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(runOptions.logDir, { recursive: true, mode: FOLDER_MODE });
    // ```
    create_log_directory(resolved.options.log_dir.as_str())?;
    // What: Read the virtual provider record when the run drives that backend.
    // Why: The arm script's guest name follows the recorded hostname rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const provider = backend.kind === 'local-beam-gcloud' ? recordedProviderOf({ name }) : '';
    // ```
    let provider: String = virtual_provider_word(
        &resolved.backend,
        resolved.options.name.as_str(),
        environment,
    );
    // What: Convert the backend and provider into the script-helper words.
    // Why: Detached starts and arm naming use the smaller backend word record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = { ...backend, hostnameRule: { kind: 'from-provider', provider } };
    // ```
    let backend_words: GuestScriptBackendWords =
        execution_backend_words_with_provider(&resolved.backend, provider.as_str());
    // What: Build the chosen guest facts for dispatch calls.
    // Why: Every step method receives the guest name and log folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = { name: runOptions.name, logDir: runOptions.logDir };
    // ```
    let chosen = resolved.options.chosen();
    // What: Build the run context over the caller's runner and package root.
    // Why: All steps share one prepared-guest record and backend.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // module-level backend and prepared set
    // ```
    let mut run: RemovalForceRun<'_, Runner> = RemovalForceRun::new(
        resolved.options,
        resolved.backend,
        backend_words,
        runner,
        package_root.to_path_buf(),
    );
    // What: Dispatch one known step to its typed method.
    // Why: Each step returns the shared refusal or success.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await step(chosen);
    // ```
    return match step {
        RemovalForceStep::Create => run.recipe(&chosen, "create"),
        RemovalForceStep::Prepare => run.recipe(&chosen, "prepare"),
        RemovalForceStep::Build => run.build(&chosen),
        RemovalForceStep::Arm => run.arm(&chosen),
        RemovalForceStep::Destroy => run.recipe(&chosen, "destroy"),
        RemovalForceStep::All => run.all(&chosen, reporter),
    };
}

/// What:
///  Parse argument words and run the removal-force command through the injected runner and reporter.
///  `argv` is borrowed and a clap grammar failure returns a plain refusal carrying clap's text.
/// Why:
///  Tests and callers can exercise the whole CLI as one function without
///  starting a process or changing process-wide state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runRemovalForceCli(argv, environment, defaults, runner, reporter)
/// ```
pub fn run_removal_force_cli<Runner: ProgramRunner, Reporter: GuestRunReporter>(
    argv: &[String],
    environment: &RemovalForceCliEnvironment,
    default_name: &str,
    default_log_dir: &str,
    package_root: &Path,
    runner: &mut Runner,
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal> {
    // What: Parse the caller's words into the typed command.
    // Why: The documented flags get clap's grammar and defaults resolution.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = parseCommand(argv);
    // ```
    let command: RemovalForceCommand = match parse_removal_force_command(argv) {
        Ok(parsed) => parsed,
        Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
    };
    return run_removal_force_command(
        &command,
        environment,
        default_name,
        default_log_dir,
        package_root,
        runner,
        reporter,
    );
}
