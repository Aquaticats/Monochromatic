//! Command line,
//! backend resolution and default log folder of the ZFS doctor driver.

/// Import the name of the default log folder inside the CLI package.
/// What:
///     `DEFAULT_LOG_DIRECTORY_NAME` is `doctor-route-guest-logs`,
///     the folder under the CLI package's `target` folder that holds this driver's logs.
/// Why:
///     `default_check_guest_doctor_log_directory` joins it under the CLI package folder to build the default path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { defaultLogDirectoryName } from './check-guest-doctor-constants.ts';
/// ```
use crate::check_guest_doctor_constants::DEFAULT_LOG_DIRECTORY_NAME;
/// Import the resolved guest backend record.
/// What:
///     `GuestBackend` names the backend,
///     its `mvm` argument words and its hostname rule.
/// Why:
///     `check_guest_doctor_backend` resolves one from the command line or the environment,
///     and the driver builds every step over it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the shared backend lookup.
/// What:
///     `guest_backend_word_of(argv)` reads the command line's `--backend` word,
///     `resolve_guest_backend(raw, env_word)` resolves it or `MVM_BACKEND` into a backend
///     and refuses a missing or unknown word with `GuestBackendChoiceError`.
/// Why:
///     `check_guest_doctor_backend` uses both so its flag name,
///     environment fallback and refusal sentence stay the shared ones.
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
/// Import the shared option reader and its record.
/// What:
///     `guest_driver_options(argv, default_name, default_log_dir)` reads the step word,
///     name,
///     log folder and `--keep-guest` flag;
///     `GuestDriverOptions` is the record it answers.
/// Why:
///     `read_check_guest_doctor_options` applies that one reader to the doctor's defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type GuestDriverOptions, guestDriverOptions } from './mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_options_options::{
    GuestDriverOptions,
    guest_driver_options,
};
/// Import the borrowed path type of the CLI package folder.
/// What:
///     `Path` is a borrowed filesystem path,
///     whose owned sibling is `PathBuf`;
///     the default folder builder borrows the package folder.
/// Why:
///     `default_check_guest_doctor_log_directory` only reads the package folder to join the target path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathLike } from 'node:fs';
/// ```
use std::path::Path;

/// The six steps the driver accepts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckGuestDoctorStep {
    /// Create the guest after reading the listing.
    Create,
    /// Prepare OpenZFS,
    /// Rust and nextest inside the guest.
    Prepare,
    /// Push a snapshot and build inside the guest.
    Build,
    /// Run all three arms and judge their markers.
    Arm,
    /// Destroy or keep the guest.
    Destroy,
    /// Run create,
    /// prepare,
    /// build,
    /// arm and destroy in order.
    All,
}

/// The step words in refusal order.
pub const CHECK_GUEST_DOCTOR_STEP_WORDS: [&str; 6] =
    ["create", "prepare", "build", "arm", "destroy", "all"];

/// Default log folder below the wrapper package directory.
pub fn default_check_guest_doctor_log_directory(
    cli_package_directory: &Path,
) -> String {
    let folder = cli_package_directory
        .join("target")
        .join(DEFAULT_LOG_DIRECTORY_NAME);
    return folder.to_string_lossy().into_owned();
}

/// Read the shared driver options with the doctor driver's defaults.
pub fn read_check_guest_doctor_options(
    argv: &[String],
    default_name: &str,
    default_log_dir: &str,
) -> GuestDriverOptions {
    return guest_driver_options(argv, default_name, default_log_dir);
}

/// Resolve `--backend` or `MVM_BACKEND` before any step runs.
pub fn check_guest_doctor_backend(
    argv: &[String],
    env_word: Option<&str>,
) -> Result<GuestBackend, GuestBackendChoiceError> {
    let word: String = guest_backend_word_of(argv);
    let raw: Option<&str> = if word.is_empty() {
        None
    } else {
        Some(word.as_str())
    };
    return resolve_guest_backend(raw, env_word);
}

/// Read one step word as its typed variant.
pub fn check_guest_doctor_step(step: &str) -> Option<CheckGuestDoctorStep> {
    return match step {
        "create" => Some(CheckGuestDoctorStep::Create),
        "prepare" => Some(CheckGuestDoctorStep::Prepare),
        "build" => Some(CheckGuestDoctorStep::Build),
        "arm" => Some(CheckGuestDoctorStep::Arm),
        "destroy" => Some(CheckGuestDoctorStep::Destroy),
        "all" => Some(CheckGuestDoctorStep::All),
        _ => None,
    };
}

/// The plain Error sentence for an unknown step word.
pub fn unknown_check_guest_doctor_step_message(step: &str) -> String {
    let joined: String = CHECK_GUEST_DOCTOR_STEP_WORDS.join(", ");
    let with_or: String = joined.replace(", all", " or all");
    return format!("unknown step {step}; give {with_or}");
}
