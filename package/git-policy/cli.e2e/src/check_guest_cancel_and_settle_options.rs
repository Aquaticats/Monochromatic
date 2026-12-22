//! What:
//!  Command-line and environment resolution for the guest cancel-and-settle driver.
//! Why:
//!  The TypeScript driver reads one step word,
//!  four shared flags,
//!  `MVM_BACKEND`,
//!  the virtual provider record folder and an optional `CHECK_HOME` child environment.
//!  The shared guest option modules own the parser and backend rules;
//!  this module binds them to the driver without touching process state in tests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const options = options();
//! const backend = guestBackend();
//! ```
use clap::error::Error as ClapError;
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::{
    execution_backend_words_of,
    execution_backend_words_with_provider,
    guest_cli_backend_from_command,
    guest_cli_options_from_command,
};
use git_policy_cli_container_tests::guest_options_backend::{
    GUEST_BACKEND_ENV_VAR,
    GuestBackend,
    GuestBackendKind,
    PROVIDER_RECORDS_DIR_ENV,
    provider_records_folder,
    recorded_provider_of,
};
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
use git_policy_cli_container_tests::guest_options_clap::{
    GuestDriverCommand,
    parse_guest_driver_command,
};
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use std::collections::BTreeMap;
use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

use crate::check_guest_cancel_and_settle_scripts::{
    DEFAULT_GUEST_NAME,
    default_log_dir,
};

/// The environment variable a check uses to give a driver's children disposable folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE = 'CHECK_HOME';
/// ```
pub const CHECK_HOME_ENV_VAR: &str = "CHECK_HOME";

/// Import the shared directory creation helper for the check environment.
/// What:
///     `create_dir_all` makes the nested check folders;
///     a manual loop would duplicate recursive creation.
/// Why:
///     The child environment setup creates the same seven folders as the TypeScript helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, chmod } from 'node:fs/promises';
/// ```
use std::fs::{
    create_dir_all,
    set_permissions,
};

/// Import the shared recursive directory builder for log folders.
/// What:
///     `DirBuilder` with `DirBuilderExt::mode` creates missing folders with owner-only mode;
///     `create_dir_all` alone cannot state the new directory mode.
/// Why:
///     The driver's log folder must be created with `0700` only where it does not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(logDir, { recursive: true, mode: 0o700 });
/// ```
use std::fs::DirBuilder;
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

    /// Read the child environment a guest driver's children are given.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const given = await environmentAGuestDriversChildIsGiven();
    /// ```
    pub fn guest_driver_child_environment(&self) -> Result<Vec<(String, String)>, GuestScriptRefusal> {
        // An absent or empty CHECK_HOME leaves this process's environment standing.
        let Some(folder_text) = self.variables.get(CHECK_HOME_ENV_VAR) else {
            return Ok(self.variables.clone().into_iter().collect());
        };
        if folder_text.is_empty() {
            return Ok(self.variables.clone().into_iter().collect());
        }
        // Build the seven disposable folders under the named check folder.
        let folder: PathBuf = PathBuf::from(folder_text);
        let home: PathBuf = folder.join("home");
        let runtime: PathBuf = folder.join("runtime");
        let temporary: PathBuf = folder.join("tmp");
        let cache: PathBuf = folder.join("cache");
        let config: PathBuf = folder.join("config");
        let data: PathBuf = folder.join("data");
        let state: PathBuf = folder.join("state");
        let folders: [&Path; 7] = [
            home.as_path(),
            runtime.as_path(),
            temporary.as_path(),
            cache.as_path(),
            config.as_path(),
            data.as_path(),
            state.as_path(),
        ];
        for one in folders {
            create_dir_all(one)
                .map_err(|error| return GuestScriptRefusal::plain(error.to_string()))?;
        }
        // The runtime folder holds sockets and must belong to this account alone.
        set_permissions(
            runtime.as_path(),
            Permissions::from_mode(FOLDER_MODE),
        )
        .map_err(|error| return GuestScriptRefusal::plain(error.to_string()))?;
        // Copy the inherited variables while dropping the account's two session places.
        let mut variables: BTreeMap<String, String> = self.variables.clone();
        variables.remove("DBUS_SESSION_BUS_ADDRESS");
        variables.remove("XDG_RUNTIME_DIR");
        variables.insert(String::from("HOME"), home.to_string_lossy().into_owned());
        variables.insert(
            String::from("TMPDIR"),
            temporary.to_string_lossy().into_owned(),
        );
        variables.insert(String::from("TMP"), temporary.to_string_lossy().into_owned());
        variables.insert(
            String::from("XDG_CACHE_HOME"),
            cache.to_string_lossy().into_owned(),
        );
        variables.insert(
            String::from("XDG_CONFIG_HOME"),
            config.to_string_lossy().into_owned(),
        );
        variables.insert(
            String::from("XDG_DATA_HOME"),
            data.to_string_lossy().into_owned(),
        );
        variables.insert(
            String::from("XDG_RUNTIME_DIR"),
            runtime.to_string_lossy().into_owned(),
        );
        variables.insert(
            String::from("XDG_STATE_HOME"),
            state.to_string_lossy().into_owned(),
        );
        variables.insert(
            String::from(CHECK_HOME_ENV_VAR),
            folder.to_string_lossy().into_owned(),
        );
        return Ok(variables.into_iter().collect());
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
