//! What:
//!  Command-line and environment resolution for the guest cancel-and-settle driver.
//! Why:
//!  The TypeScript driver reads one step word,
//!  four shared flags,
//!  `MVM_BACKEND` and the virtual provider record folder.
//!  The shared guest option modules own the parser and backend rules;
//!  this module binds them to the driver without touching process state in tests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const options = options();
//! const backend = guestBackend();
//! ```
/// Import `clap`'s parse error type.
///
/// What:
///     `clap` is the most used command line parser for Rust;
///     its `Error` type holds the usage refusal a mistyped command line earns,
///     whose sibling the refusal sentence is not the error itself;
///     its sibling a plain `String` would lose the usage hint `clap` adds.
/// Why:
///     `parse_driver_command` passes the shared parser's refusal through unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ParseError } from './guest-options-clap.ts';
/// ```
use clap::error::Error as ClapError;
/// Import the hooks that turn one parsed command into backend words and options.
///
/// What:
///     `execution_backend_words_of` builds a concrete backend's script words,
///     `execution_backend_words_with_provider` the same for a virtual provider,
///     `guest_cli_backend_from_command` resolves the backend from the parsed command and environment,
///     and `guest_cli_options_from_command` applies this workspace's option defaults;
///     their sibling calling the shared parsers twice would let the two orders drift.
/// Why:
///     the driver resolves its backend and options through these shared hooks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   executionBackendWordsOf, executionBackendWordsWithProvider, guestCliBackendFromCommand,
///   guestCliOptionsFromCommand,
/// } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::{
    execution_backend_words_of,
    execution_backend_words_with_provider,
    guest_cli_backend_from_command,
    guest_cli_options_from_command,
};
/// Import the backend record and the virtual provider helpers.
///
/// What:
///     `GUEST_BACKEND_ENV_VAR` names the variable a command line without `--backend` falls back to,
///     `GuestBackend` is the resolved backend record,
///     `GuestBackendKind` names its kind,
///     `PROVIDER_RECORDS_DIR_ENV` names the override variable for the provider record folder,
///     `provider_records_folder` resolves that folder,
///     and `recorded_provider_of` reads one guest's recorded provider;
///     their sibling literals here would drift from the shared backend module.
/// Why:
///     the driver reads those variables to resolve its backend and virtual provider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   GUEST_BACKEND_ENV_VAR, GuestBackend, GuestBackendKind, PROVIDER_RECORDS_DIR_ENV, providerRecordsFolder,
///   recordedProviderOf,
/// } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_backend::{
    GUEST_BACKEND_ENV_VAR,
    GuestBackend,
    GuestBackendKind,
    PROVIDER_RECORDS_DIR_ENV,
    provider_records_folder,
    recorded_provider_of,
};
/// Import the owner-only folder mode new log folders get.
///
/// What:
///     `FOLDER_MODE` is the permission number a new log folder gets so only its owner may enter;
///     its sibling a literal here would drift from the shared bounds.
/// Why:
///     `make_log_folder` builds new folders with this mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_MODE } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
/// Import the parsed command record and its shared parser.
///
/// What:
///     `GuestDriverCommand` is the raw parsed command line `clap` answers with,
///     and `parse_guest_driver_command` parses one argument list with the shared grammar;
///     their sibling a hand parser here would drift from the shared usage text.
/// Why:
///     the driver parses its command line through the shared parser and passes the result on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestDriverCommand, parseGuestDriverCommand } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_clap::{
    GuestDriverCommand,
    parse_guest_driver_command,
};
/// Import the parsed driver options record.
///
/// What:
///     `GuestDriverOptions` holds the step word,
///     guest name,
///     log folder and keep flag the shared option reader resolved;
///     its sibling the raw command would leave defaults unapplied.
/// Why:
///     the driver's resolved invocation carries these options into its steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestDriverOptions } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
/// Import the smaller backend-words record the script helpers consume.
///
/// What:
///     `GuestScriptBackendWords` holds the `mvm` argument words and hostname rule of the chosen backend;
///     its sibling the full `GuestBackend` carries record fields the scripts never read.
/// Why:
///     the resolved invocation carries these words alongside the backend record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptBackendWords } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
/// Import the refusal type this driver answers on a bad backend or failed command.
///
/// What:
///     `GuestScriptRefusal` carries the refusal's class name and its sentence;
///     its sibling a bare `String` would lose the class name captured refusals compare.
/// Why:
///     the driver's resolution and step errors leave in that shared type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the sorted map type the process environment snapshot uses.
///
/// What:
///     `BTreeMap` is Rust's ordered map keyed by any comparable type;
///     its sibling `HashMap` would iterate in an arbitrary order,
///     which makes the environment comparison against captured cases flaky.
/// Why:
///     the injected process environment keeps its variables sorted so tests compare deterministically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a Map whose keys stay sorted, or Object.fromEntries(entries.sort())
/// ```
use std::collections::BTreeMap;
/// Import the borrowed and owned filesystem path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     their sibling `String` would keep the platform separator in the path text.
/// Why:
///     the driver hands the package folder as a borrowed path and stores owned paths in its records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import this driver's default guest name and log folder resolver.
/// What:
///     `DEFAULT_GUEST_NAME` is the guest name a run uses when the command line names none,
///     and `default_log_dir` resolves the default host log folder beside the wrapper's target folder;
///     their sibling literals here would drift from the captured cases.
/// Why:
///     the option reader applies these defaults when the command line leaves them out.
use crate::check_guest_cancel_and_settle_scripts::{
    DEFAULT_GUEST_NAME,
    default_log_dir,
};

/// Import the shared recursive directory builder for log folders.
///
/// What:
///     `DirBuilder` with `DirBuilderExt::mode` creates missing folders with owner-only mode;
///     its sibling `create_dir_all` alone cannot state the new directory mode.
/// Why:
///     the driver's log folder must be created with `0700` only where it does not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(logDir, { recursive: true, mode: 0o700 });
/// ```
use std::fs::DirBuilder;
/// Import the trait that gives `DirBuilder` its mode setter.
///
/// What:
///     `DirBuilderExt` is the trait whose `mode` method states the permission number a new folder gets;
///     its sibling `PermissionsExt` changes an existing path's permissions instead of a new folder's.
/// Why:
///     `make_log_folder` sets `FOLDER_MODE` on the builder before it creates the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: mkdirSync(path, { recursive: true, mode: FOLDER_MODE })
/// ```
use std::os::unix::fs::DirBuilderExt;

/// One process environment as a sorted map,
/// so tests can inject it without touching the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProcessEnvironment = Readonly<Record<string, string>>;
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ProcessEnvironment {
    /// The environment's variables in deterministic order.
    pub variables: BTreeMap<String, String>,
}

/// Give the injected process environment snapshot its reader.
///
/// What:
///     this `impl` block gives `ProcessEnvironment` one constructor that reads this process's
///     variables once into the sorted map;
///     its sibling reading the environment at each use would let two reads disagree in one run.
/// Why:
///     the driver reads the environment once and passes the snapshot to its tests.
impl ProcessEnvironment {
    /// Read this process's environment once into a map.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Object.fromEntries(Object.entries(process.env));
    /// ```
    pub fn from_process() -> ProcessEnvironment {
        // Collect every string variable inherited by the driver.
        let variables: BTreeMap<String, String> = std::env::vars().collect();
        return ProcessEnvironment { variables };
    }

}

/// The environment facts the driver's backend resolution reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { backendWord: process.env.MVM_BACKEND, providerRecords: process.env.MVM_PROVIDER_RECORDS_DIR, home: homedir() };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DriverEnvironment {
    /// The `MVM_BACKEND` word a line without `--backend` falls back to.
    pub backend_env_word: Option<String>,
    /// The `MVM_PROVIDER_RECORDS_DIR` override for the virtual provider record folder.
    pub provider_records_override: Option<String>,
    /// The account's home folder used for the default provider record folder.
    pub home: PathBuf,
}

/// Give the driver environment record its constructor from a snapshot.
///
/// What:
///     this `impl` block gives `DriverEnvironment` one constructor that reads `MVM_BACKEND`,
///     the provider record override and `HOME` out of an injected snapshot;
///     its sibling reading the live process would make tests depend on the caller's environment.
/// Why:
///     the driver derives its backend resolution inputs from the injected snapshot through it.
impl DriverEnvironment {
    /// Derive the driver environment from one injected process environment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// {
    ///   backendWord: process.env.MVM_BACKEND,
    ///   providerRecords: process.env.MVM_PROVIDER_RECORDS_DIR,
    ///   home: homedir(),
    /// };
    /// ```
    pub fn from_process_environment(environment: &ProcessEnvironment) -> DriverEnvironment {
        // Read each variable by its shared name from the injected map.
        let backend_env_word: Option<String> = environment
            .variables
            .get(GUEST_BACKEND_ENV_VAR)
            .cloned();
        let provider_records_override: Option<String> = environment
            .variables
            .get(PROVIDER_RECORDS_DIR_ENV)
            .cloned();
        let home: PathBuf = match environment.variables.get("HOME") {
            Some(value) => PathBuf::from(value),
            None => PathBuf::new(),
        };
        return DriverEnvironment {
            backend_env_word,
            provider_records_override,
            home,
        };
    }
}

/// The parsed options,
/// resolved backend and backend script words of one driver run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { options, backend, backendWords };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DriverInvocation {
    /// The parsed driver options with their defaults applied.
    pub options: GuestDriverOptions,
    /// The backend that wins from `--backend` or `MVM_BACKEND`.
    pub backend: GuestBackend,
    /// The smaller backend words record the script helpers consume.
    pub backend_words: GuestScriptBackendWords,
}

/// Parse the command line with the shared clap grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseGuestDriverCommand(argv);
/// ```
pub fn parse_driver_command(argv: &[String]) -> Result<GuestDriverCommand, ClapError> {
    // Delegate to the shared clap parser so usage diagnostics stay shared.
    return parse_guest_driver_command(argv);
}

/// Convert a parsed command into driver options with this workspace's defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// guestDriverOptions({ argv, defaultName: DEFAULT_GUEST_NAME, defaultLogDir });
/// ```
pub fn driver_options_from_command(
    command: &GuestDriverCommand,
    package_root: &Path,
) -> GuestDriverOptions {
    // Resolve the default log folder from the injected package folder.
    let default_folder: String = default_log_dir(package_root);
    return guest_cli_options_from_command(
        command,
        DEFAULT_GUEST_NAME,
        default_folder.as_str(),
    );
}

/// Resolve the backend words for a backend and guest name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// backendWordsFor(backend, guestName);
/// ```
pub fn driver_backend_words(
    backend: &GuestBackend,
    guest_name: &str,
    environment: &DriverEnvironment,
) -> GuestScriptBackendWords {
    // Concrete backends need no provider record read.
    if backend.kind != GuestBackendKind::LocalBeamGcloud {
        return execution_backend_words_of(backend);
    }
    // The virtual provider's hostname comes from its record file.
    let records_directory: PathBuf = provider_records_folder(
        environment.home.as_path(),
        environment.provider_records_override.as_deref(),
    );
    let provider: String = recorded_provider_of(guest_name, records_directory.as_path());
    return execution_backend_words_with_provider(backend, provider.as_str());
}

/// Resolve options,
/// backend and backend words from one parsed command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const options = options();
/// const backend = guestBackend();
/// ```
pub fn resolve_driver_invocation(
    command: &GuestDriverCommand,
    package_root: &Path,
    environment: &DriverEnvironment,
) -> Result<DriverInvocation, GuestScriptRefusal> {
    // Apply options defaults before resolving the backend, as the TypeScript driver does.
    let options: GuestDriverOptions = driver_options_from_command(command, package_root);
    // Map the backend refusal into the shared refusal record with class name `Error`.
    let backend: GuestBackend = match guest_cli_backend_from_command(
        command,
        environment.backend_env_word.as_deref(),
    ) {
        Ok(resolved) => resolved,
        Err(error) => {
            return Err(GuestScriptRefusal::plain(error.message().to_owned()));
        }
    };
    // Resolve the hostname and shared-folder words for this guest name.
    let backend_words: GuestScriptBackendWords =
        driver_backend_words(&backend, options.name.as_str(), environment);
    return Ok(DriverInvocation {
        options,
        backend,
        backend_words,
    });
}

/// Create the driver's log folder if it does not exist,
/// with owner-only permissions on new folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(logDir, { recursive: true, mode: FOLDER_MODE });
/// ```
pub fn make_log_folder(log_dir: &str) -> Result<(), GuestScriptRefusal> {
    // Create missing folders with mode 0700 and leave existing folders unchanged.
    let mut builder: DirBuilder = DirBuilder::new();
    builder.recursive(true);
    builder.mode(FOLDER_MODE);
    return match builder.create(log_dir) {
        Ok(()) => Ok(()),
        Err(error) => Err(GuestScriptRefusal::plain(error.to_string())),
    };
}
