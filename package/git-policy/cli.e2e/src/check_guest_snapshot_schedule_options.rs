//! What:
//!  The command line options,
//!  backend resolution,
//!  default log directory and step word table of the guest snapshot schedule driver.
//! Why:
//!  The driver reads its options with the shared legacy word scan,
//!  resolves its backend before any step runs,
//!  and rejects an unknown step with one exact sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
//! const backend = guestBackend();
//! const step = steps.get(chosen.step);
//! ```

/// Import the backend record and its resolution helpers.
/// What:
///     `GuestBackend` owns the selected backend's words and hostname rule,
///     and `resolve_guest_backend` turns a word into that record;
///     the sibling `guest_backend_of` takes an already parsed kind.
/// Why:
///     The driver resolves `--backend` and `MVM_BACKEND` before any step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveGuestBackend, guestBackendWordOf } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the backend resolution refusal and its two helpers.
/// What:
///     `GuestBackendChoiceError` carries the no-backend or unknown-backend sentence with the `Error` class name;
///     `guest_backend_word_of(kind)` answers the word naming one backend kind and `resolve_guest_backend` resolves a
///     word.
/// Why:
///     `check_guest_snapshot_schedule_backend` turns the error into a refusal and the backend word table reads the
///     kind's word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestBackendWordOf, resolveGuestBackend, type GuestBackendChoiceError } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend_resolution::{
    GuestBackendChoiceError,
    guest_backend_word_of,
    resolve_guest_backend,
};
/// Import the shared option scanner and typed options record.
/// What:
///     `guest_driver_options` reads the step,
/// name,
/// log folder and keep flag from an argument list;
///     `GuestDriverOptions` owns those four answers.
/// Why:
///     The TypeScript driver reads flags with this first-occurrence rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestDriverOptions } from './mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_options_options::{
    GuestDriverOptions,
    guest_driver_options,
};
/// Import the path type for the wrapper package directory.
/// What:
///     `Path` is a borrowed filesystem path view;
///     the sibling `PathBuf` would own a copy the read does not keep.
/// Why:
///     The default log folder is resolved below the wrapper package folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::Path;

/// Import the fixed default log folder name.
/// What:
///     `DEFAULT_LOG_DIRECTORY_NAME` is the folder name the driver appends below the wrapper package's `target` folder;
///     the sibling guest name default is not a folder name.
/// Why:
///     The default log directory must match the TypeScript driver's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_LOG_DIRECTORY_NAME } from './constants';
/// ```
use crate::check_guest_snapshot_schedule_constants::DEFAULT_LOG_DIRECTORY_NAME;

/// What:
///  The six steps the driver accepts.
///  The enum lists only those words,
///  unlike a string which could hold a typo.
/// Why:
///  The runner dispatches on a closed set of step kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Step = 'create' | 'prepare' | 'build' | 'arm' | 'destroy' | 'all';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckGuestSnapshotScheduleStep {
    /// Create the throwaway guest after reading the backend listing.
    Create,
    /// Prepare OpenZFS,
    /// Rust and both Sanoid releases inside the guest.
    Prepare,
    /// Push a snapshot and build the wrapper test binary inside the guest.
    Build,
    /// Run the Sanoid coverage arm and judge its printed markers.
    Arm,
    /// Destroy the guest,
    /// or keep it when `--keep-guest` was given.
    Destroy,
    /// Run create,
    /// prepare,
    /// build,
    /// arm and destroy in order.
    All,
}

/// What:
///  The step words in the order the refusal sentence lists them.
///  The array borrows static words rather than owning strings.
/// Why:
///  The unknown-step refusal lists these words in this order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...steps.keys()].join(', ');
/// ```
pub const CHECK_GUEST_SNAPSHOT_SCHEDULE_STEP_WORDS: [&str; 6] = [
    "create",
    "prepare",
    "build",
    "arm",
    "destroy",
    "all",
];

/// What:
///  Resolve the default log folder below the wrapper package directory.
///  `cli_package_directory` is borrowed because the caller keeps the path;
///  the result owns the folder text because it becomes an option value.
/// Why:
///  A run that names no `--log-dir` writes beside the wrapper's own target folder,
///  as the TypeScript driver does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', 'target', DEFAULT_LOG_DIRECTORY_NAME);
/// ```
pub fn default_check_guest_snapshot_schedule_log_directory(
    cli_package_directory: &Path,
) -> String {
    // What: `.join("target").join(DEFAULT_LOG_DIRECTORY_NAME)` builds the
    // owned path below the wrapper package folder.
    // Why: The TypeScript resolution names this folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(cliPackageDirectory, 'target', DEFAULT_LOG_DIRECTORY_NAME);
    // ```
    let default_folder = cli_package_directory
        .join("target")
        .join(DEFAULT_LOG_DIRECTORY_NAME);
    // What: `.to_string_lossy().into_owned()` copies the path text into an
    // owned String.
    // Why: The options record owns the folder text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return String(defaultFolder);
    // ```
    return default_folder.to_string_lossy().into_owned();
}

/// What:
///  Read the step,
///  guest name,
///  log folder and keep flag from one command line.
///  `argv` and the default texts are borrowed;
///  the returned `GuestDriverOptions` owns every parsed value.
/// Why:
///  The driver keeps the same flag rules as every guest driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// guestDriverOptions({ argv, defaultName, defaultLogDir });
/// ```
pub fn read_check_guest_snapshot_schedule_options(
    argv: &[String],
    default_name: &str,
    default_log_dir: &str,
) -> GuestDriverOptions {
    // What: Delegate to the shared scanner so first-occurrence, last-word flag
    // and bare-flag rules stay identical.
    // Why: Duplicating the scan would risk changing CLI behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return guestDriverOptions({ argv, defaultName, defaultLogDir });
    // ```
    return guest_driver_options(argv, default_name, default_log_dir);
}

/// What:
///  Resolve this run's backend from its own `--backend` word and the `MVM_BACKEND` environment word.
///  Both words are borrowed for the resolution;
///  the returned backend owns its argument words and hostname rule.
/// Why:
///  The TypeScript driver resolves its backend at module load before it reads options or dispatches a step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolveGuestBackend({ raw: guestBackendWordOf({ argv }) || undefined, env: { MVM_BACKEND: envWord } });
/// ```
pub fn check_guest_snapshot_schedule_backend(
    argv: &[String],
    env_word: Option<&str>,
) -> Result<GuestBackend, GuestBackendChoiceError> {
    // What: `word` is the `--backend` value the shared scan finds, or empty
    // text when the line gives none.
    // Why: An empty explicit word must fall through to the environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backendWord = guestBackendWordOf({ argv });
    // ```
    let word: String = guest_backend_word_of(argv);
    // What: `raw` borrows the word when non-empty and is None otherwise.
    // Why: The resolver treats an absent word differently from an empty word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = backendWord === '' ? undefined : backendWord;
    // ```
    let raw: Option<&str> = if word.is_empty() {
        None
    } else {
        Some(word.as_str())
    };
    // What: Resolve the backend and return its typed success or refusal.
    // Why: A missing or unknown backend refuses before any step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolveGuestBackend({ raw, env: { MVM_BACKEND: envWord } });
    // ```
    return resolve_guest_backend(raw, env_word);
}

/// What:
///  Read one step word as its closed enum value.
///  `step` is borrowed and the answer borrows no stored data.
/// Why:
///  The driver refuses an unknown step before creating the log directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// steps.get(chosen.step);
/// ```
pub fn check_guest_snapshot_schedule_step(
    step: &str,
) -> Option<CheckGuestSnapshotScheduleStep> {
    // What: Match the exact step words to their enum variants.
    // Why: No other word names a step of this driver.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (step === 'create') return Step.Create; ...
    // ```
    return match step {
        "create" => Some(CheckGuestSnapshotScheduleStep::Create),
        "prepare" => Some(CheckGuestSnapshotScheduleStep::Prepare),
        "build" => Some(CheckGuestSnapshotScheduleStep::Build),
        "arm" => Some(CheckGuestSnapshotScheduleStep::Arm),
        "destroy" => Some(CheckGuestSnapshotScheduleStep::Destroy),
        "all" => Some(CheckGuestSnapshotScheduleStep::All),
        _ => None,
    };
}

/// What:
///  Build the refusal sentence for an unknown step word.
///  `step` is borrowed to quote the word the caller typed;
///  the result owns the sentence the driver throws.
/// Why:
///  A mistyped step must stop before the log folder is made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `unknown step '${chosen.step}'; use ${[...steps.keys()].join(', ')}`
/// ```
pub fn unknown_check_guest_snapshot_schedule_step_message(step: &str) -> String {
    // What: `joined` is the comma-separated step list in table order.
    // Why: The refusal names every accepted word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const joined = [...steps.keys()].join(', ');
    // ```
    let joined: String = CHECK_GUEST_SNAPSHOT_SCHEDULE_STEP_WORDS.join(", ");
    // What: `format!` builds the quoted unknown-step sentence.
    // Why: The driver throws this exact text as GuestDriverError.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `unknown step '${step}'; use ${joined}`;
    // ```
    return format!("unknown step '{step}'; use {joined}");
}
