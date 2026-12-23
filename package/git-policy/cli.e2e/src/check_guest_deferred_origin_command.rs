//! What:
//!  The clap command line of the deferred-origin guest driver and its
//!  conversion into the shared guest driver options and backend record.
//! Why:
//!  The accepted port plan parses new flags with clap.
//!  The shared `GuestDriverCommand` limits `--backend` with a `ValueEnum`,
//!  which would report a mistyped word with clap's exit status and sentence instead of the
//!  shared backend refusal the TypeScript driver prints.
//!  This command keeps `--backend` as text and resolves it through the shared resolver,
//!  while its other flags convert through the shared option conversion.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
//! const backend = resolveGuestBackend({ raw: guestBackendWord, env });
//! ```

/// Import clap's derive parser.
/// What:
///     `Parser` turns a struct's annotated fields into a typed argument
///     grammar and `try_parse_from` returns errors instead of exiting
///     (siblings `Command` and `Arg` build the same grammar by hand).
/// Why:
///     The command line is known now,
/// so one struct owns every flag,
/// the help name and the parse errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;

/// Import the shared clap command record and conversion hook.
/// What:
///     `GuestDriverCommand` holds the shared flags and `guest_cli_options_from_command`
///     converts it into `GuestDriverOptions` with defaults
///     (sibling `parse_guest_driver_command` parses the shared grammar).
/// Why:
///     The other flags reuse the shared defaults and conversion,
/// while this command's backend stays text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestDriverOptions } from './mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::guest_cli_options_from_command;
/// Import the shared clap command record whose flags this driver reuses.
/// What:
///     `GuestDriverCommand` is the shared clap struct with `step`,
///     `name`,
///     `log_dir`,
///     `keep_guest` and `backend` fields,
///     which `options_from_command` fills with this command's flags.
/// Why:
///     Building that record from the parsed command lets the shared conversion own every default
///     and the empty-step rule,
///     so this driver does not repeat them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestDriverCommand } from './mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_options_clap::GuestDriverCommand;
/// Import the shared driver options record the conversion answers with.
/// What:
///     `GuestDriverOptions` holds the resolved step,
///     guest name,
///     log folder and `--keep-guest` flag with the driver's defaults already applied.
/// Why:
///     `options_from_command` returns this record,
///     which the driver reads for the step word,
///     the guest name and the log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestDriverOptions } from './mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;

/// Import the shared backend resolver and its refusal.
/// What:
///     `resolve_guest_backend` reads the explicit or environment word and
///     answers a `GuestBackend` or `GuestBackendChoiceError` (sibling
///     `guest_backend_of` builds one known kind directly).
/// Why:
///     The TypeScript driver resolves `--backend` then `MVM_BACKEND` and
///     prints the shared refusal for missing or unknown words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveGuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the backend resolver and its refusal type.
/// What:
///     `resolve_guest_backend(raw_word, env_word)` answers a `GuestBackend` from the explicit word or `MVM_BACKEND`
///     and refuses a missing or unknown word with `GuestBackendChoiceError`.
/// Why:
///     `backend_from_command` returns the resolved backend or that shared refusal,
///     so a mistyped `--backend` prints the shared sentence rather than clap's own error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveGuestBackend, type GuestBackendChoiceError } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend_resolution::{
    GuestBackendChoiceError,
    resolve_guest_backend,
};

/// What:
///  One deferred-origin guest driver command line:
///  a step word and the four shared driver flags.
///  `step`,
///  `name`,
///  `log_dir` and `backend` are `Option<String>` because each
///  may be absent and the caller's default or resolver decides
///  (sibling plain `String` would force a parser default or lose absence);
///  `keep_guest` is a plain `bool` because presence alone means keep.
/// Why:
///  The driver dispatches on the step and names the guest,
///  log folder and backend from these parsed fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Command = {
///   readonly step?: string;
///   readonly name?: string;
///   readonly logDir?: string;
///   readonly keepGuest: boolean;
///   readonly backend?: string;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Parser)]
#[command(
    name = "check_guest_deferred_origin",
    about = "Runs one deferred-origin guest driver step with the shared guest flags.",
    long_about = None,
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct DeferredOriginCommand {
    /// The step word (`create`,
    /// `prepare`,
    /// `run`,
    /// `destroy` or `all`).
    #[arg(value_name = "STEP", allow_hyphen_values = true)]
    pub step: Option<String>,
    /// The guest name from `--name`,
    /// or absent for the driver default.
    #[arg(long = "name", value_name = "GUEST")]
    pub name: Option<String>,
    /// The log folder from `--log-dir`,
    /// or absent for the driver default.
    #[arg(long = "log-dir", value_name = "FOLDER")]
    pub log_dir: Option<String>,
    /// Whether `--keep-guest` was given.
    #[arg(long = "keep-guest")]
    pub keep_guest: bool,
    /// The backend word from `--backend`,
    /// or absent to read `MVM_BACKEND`.
    #[arg(long = "backend", value_name = "BACKEND")]
    pub backend: Option<String>,
}

/// Parse the arguments after the program name into one command record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseGuestDriverCommand(argv);
/// ```
pub fn parse_deferred_origin_command(
    argv: &[String]
) -> Result<DeferredOriginCommand, clap::Error> {
    // What: Reserve room for the program word clap expects at index zero.
    // Why:  `try_parse_from` reads the first item as the program name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = ['check_guest_deferred_origin', ...argv];
    // ```
    let mut words: Vec<String> = Vec::with_capacity(argv.len() + 1);
    words.push(String::from("check_guest_deferred_origin"));
    words.extend(argv.iter().cloned());
    // What: Parse the words into the typed command without exiting.
    // Why:  The binary reports clap's exit status and message, while tests
    //       read the error directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parse(words);
    // ```
    return DeferredOriginCommand::try_parse_from(words);
}

/// Convert the command's shared flags into the shared driver options record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// guestDriverOptions({ argv, defaultName, defaultLogDir });
/// ```
pub fn options_from_command(
    command: &DeferredOriginCommand,
    default_name: &str,
    default_log_dir: &str,
) -> GuestDriverOptions {
    // What: Copy the shared flags into the shared clap record with no backend
    // choice, which the options conversion does not read.
    // Why:  The shared conversion owns every default and empty-step rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sharedCommand = { step: command.step, name: command.name, logDir: command.logDir, keepGuest: command.keepGuest, backend: undefined };
    // ```
    let shared_command: GuestDriverCommand = GuestDriverCommand {
        step: command.step.clone(),
        name: command.name.clone(),
        log_dir: command.log_dir.clone(),
        keep_guest: command.keep_guest,
        backend: None,
    };
    // What: Convert through the shared hook with the driver's defaults.
    // Why:  One implementation owns the default name and log folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return guestDriverOptionsFromCommand(sharedCommand, defaultName, defaultLogDir);
    // ```
    return guest_cli_options_from_command(&shared_command, default_name, default_log_dir);
}

/// Resolve the run's backend from `--backend` and `MVM_BACKEND`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolveGuestBackend({ raw: backendWord, env });
/// ```
pub fn backend_from_command(
    command: &DeferredOriginCommand,
    env_word: Option<&str>,
) -> Result<GuestBackend, GuestBackendChoiceError> {
    // What: Resolve the explicit word or the environment word through the
    // shared resolver.
    // Why:  Its precedence, fallback and refusals match the TypeScript driver.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolveGuestBackend({ raw: command.backend, env: { MVM_BACKEND: envWord } });
    // ```
    return resolve_guest_backend(command.backend.as_deref(), env_word);
}
