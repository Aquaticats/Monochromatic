//! What:
//!  The slot-state driver's clap command line,
//!  defaults and process environment reading.
//! Why:
//!  The driver keeps the TypeScript flags and its default guest name and log folder,
//!  while clap parses the flags and leaves the backend word for the shared resolver.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const chosen = guestDriverOptions({ argv: process.argv.slice(2), defaultName: 'git-policy-cli-slot-state', defaultLogDir: resolve(import.meta.dirname, '..', 'target', 'slot-state-guest-logs') });
//! ```

use crate::check_guest_slot_move_backend::{
    CheckGuestSlotMoveEnvironment,
    checkout_package_root,
};
use crate::check_guest_slot_move_driver::CheckGuestSlotMoveRequest;
use clap::Parser;
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The default guest name when the command line names none.
/// Why:
///  The TypeScript driver defaults every run to this throwaway guest name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'git-policy-cli-slot-state'
/// ```
pub const DEFAULT_NAME: &str = "git-policy-cli-slot-state";

/// What:
///  The one driver command line clap accepts.
/// Why:
///  Every flag the TypeScript reads stays one clap field,
///  and the backend word stays text until the shared resolver refuses an unknown one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Command = { step?: string; name?: string; logDir?: string; keepGuest: boolean; backend?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Parser)]
#[command(
    name = "check_guest_slot_move",
    about = "Runs one slot-state guest driver step with the shared guest flags.",
    disable_version_flag = true
)]
pub struct CheckGuestSlotMoveCommand {
    /// The step word,
    /// absent when the line names none.
    #[arg(value_name = "STEP")]
    pub step: Option<String>,
    /// The guest name from `--name`.
    #[arg(long = "name", value_name = "GUEST")]
    pub name: Option<String>,
    /// The log folder from `--log-dir`.
    #[arg(long = "log-dir", value_name = "FOLDER")]
    pub log_dir: Option<String>,
    /// Whether `--keep-guest` keeps the created guest for inspection.
    #[arg(long = "keep-guest")]
    pub keep_guest: bool,
    /// The backend word from `--backend`.
    #[arg(long = "backend", value_name = "BACKEND")]
    pub backend: Option<String>,
}

/// What:
///  Parse the words after the program name into the typed command.
/// Why:
///  Clap prepends no program name by itself,
///  and its error carries the usage text and refusal for malformed options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.argv.slice(2) read into typed options
/// ```
pub fn parse_command_line(
    argv: &[String],
) -> Result<CheckGuestSlotMoveCommand, clap::Error> {
    let mut words: Vec<String> = Vec::with_capacity(argv.len().saturating_add(1));
    words.push(String::from("check_guest_slot_move"));
    words.extend(argv.iter().cloned());
    return CheckGuestSlotMoveCommand::try_parse_from(words);
}

/// What:
///  The default log folder beside the TypeScript wrapper package's target folder.
/// Why:
///  The TypeScript resolves `<package/git-policy/cli>/target/slot-state-guest-logs` from its own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', 'target', 'slot-state-guest-logs');
/// ```
pub fn default_log_dir() -> String {
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let policy_folder: &Path = match manifest.parent() {
        Some(found) => found,
        None => Path::new(""),
    };
    return policy_folder
        .join("cli")
        .join("target")
        .join("slot-state-guest-logs")
        .to_string_lossy()
        .into_owned();
}

/// What:
///  Convert the parsed command into the shared driver options.
/// Why:
///  The shared option record carries the step,
///  name,
///  folder and keep flag to every step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = { step: command.step ?? '', name: command.name ?? defaultName, logDir: command.logDir ?? defaultLogDir, keepGuest: command.keepGuest };
/// ```
pub fn guest_options_of(
    command: &CheckGuestSlotMoveCommand,
    default_name: &str,
    default_log_dir: &str,
) -> GuestDriverOptions {
    let step: String = command.step.clone().unwrap_or_default();
    let name: String = command
        .name
        .clone()
        .unwrap_or_else(|| return default_name.to_owned());
    let log_dir: String = command
        .log_dir
        .clone()
        .unwrap_or_else(|| return default_log_dir.to_owned());
    return GuestDriverOptions {
        step,
        name,
        log_dir,
        keep_guest: command.keep_guest,
    };
}

/// What:
///  Turn one parsed command into the reusable request with the driver's defaults.
/// Why:
///  The binary and a caller share the same default name and log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const request = { options: guestOptionsOf(command, defaultName, defaultLogDir), backendFlagWord: command.backend };
/// ```
pub fn request_of(command: &CheckGuestSlotMoveCommand) -> CheckGuestSlotMoveRequest {
    let default_log: String = default_log_dir();
    return CheckGuestSlotMoveRequest {
        options: guest_options_of(command, DEFAULT_NAME, default_log.as_str()),
        backend_flag_word: command.backend.clone(),
    };
}

/// What:
///  Read the host facts the driver reads from its process environment.
/// Why:
///  The binary reads only the specific variables the TypeScript reads,
///  and never changes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { home: homedir(), backendEnvWord: process.env.MVM_BACKEND, providerRecordsOverride: process.env.MVM_PROVIDER_RECORDS_DIR, packageRoot: resolve(import.meta.dirname, '../../..') };
/// ```
pub fn environment_of_process() -> CheckGuestSlotMoveEnvironment {
    let home: PathBuf = match std::env::var_os("HOME") {
        Some(value) => PathBuf::from(value),
        None => PathBuf::new(),
    };
    return CheckGuestSlotMoveEnvironment {
        home,
        backend_env_word: std::env::var("MVM_BACKEND").ok(),
        provider_records_override: std::env::var("MVM_PROVIDER_RECORDS_DIR").ok(),
        package_root: checkout_package_root(),
    };
}
