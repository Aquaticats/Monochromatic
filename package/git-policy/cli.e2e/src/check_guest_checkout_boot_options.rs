//! What:
//!  The checkout boot driver's command line,
//!  defaults,
//!  backend resolution and recipe image words.
//! Why:
//!  The TypeScript driver scans one step word,
//!  the shared four flags and its own `--image` and `--kernel-release`,
//!  first occurrence winning and unknown flags ignored.
//!  Clap still admits the command line through one grammar,
//!  as the ported adoption CLI does,
//!  while the captured scan decides the values.

/// Import the driver's own defaults and its captured step table.
/// What:
///     `DEFAULT_GUEST_NAME` is `zfs-step19-arms`,
///     the guest name used when no `--name` flag holds a value;
///     `DEFAULT_LOG_FOLDER` is `target/step19-guest-logs`,
///     the folder below the CLI package's target folder;
///     `KNOWN_STEPS` lists the 25 step words the ordered table answers.
/// Why:
///     `parse_options` applies those defaults,
///     `default_log_folder` joins the relative default under the manifest folder,
///     and `is_known_step` and `unknown_step_refusal` test and list the known words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { defaultGuestName, defaultLogFolder, knownSteps } from './fixture.ts';
/// ```
use crate::check_guest_checkout_boot_constants::{
    DEFAULT_GUEST_NAME,
    DEFAULT_LOG_FOLDER,
    KNOWN_STEPS,
};
/// Import the command-line parser trait.
/// What:
///     `Parser`,
/// written above a type as `#[derive(Parser)]`,
///     makes the command-line grammar out of the type's fields and gives `try_parse_from` its checks and errors;
///     `clap` is the most used Rust command-line library,
///     and the sibling approach of building options from function calls is for programs that learn them while running.
/// Why:
///     The driver admits every word through clap's grammar before its own captured scan reads the values,
///     and the grammar is the fields of `CheckoutBootCommandLine` rather than a hand-written parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// Import the resolved guest backend record.
/// What:
///     `GuestBackend` names the backend,
///     its `mvm` argument words,
///     its hostname rule and the account its root words run as.
/// Why:
///     `resolve_driver_backend` answers one of these from the command line or `MVM_BACKEND`,
///     and the driver's whole run is built over it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from '../../bin/mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the shared backend resolution used by every guest driver.
/// What:
///     `guest_backend_word_of(argv)` reads the command line's `--backend` word;
///     `resolve_guest_backend(raw_word, env_word)` resolves that word or the environment's against the known backends
///     and refuses an unknown one.
/// Why:
///     The checkout boot driver resolves its backend the same way the other guest drivers do,
///     so the flag name,
///     the environment variable and the refusal sentence stay shared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestBackendWordOf, resolveGuestBackend } from '../../bin/mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend_resolution::{
    guest_backend_word_of,
    resolve_guest_backend,
};
/// Import the shared driver option reader and its scanned arguments.
/// What:
///     `guest_driver_options(argv, default_name, default_log_dir)` reads the step word,
///     the guest name,
///     the log folder and `--keep-guest` from the command line;
///     `run_arguments(argv)` scans the words and answers the flag values by their first occurrence.
/// Why:
///     The driver reads four shared flags through the first and its own `--image` and `--kernel-release` values through the
///     second,
///     matching the captured scan the TypeScript driver used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestDriverOptions, runArguments } from '../../bin/mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_options_options::{
    guest_driver_options,
    run_arguments,
};
/// Import the POSIX path joiner.
/// What:
///     `join_posix` joins path parts with `/` and collapses the repeated slashes,
///     so a folder and a relative part become one POSIX path.
/// Why:
///     `default_log_folder` joins the package's manifest folder with the relative default log folder,
///     which is what the captured TypeScript `path.posix.join` did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posix } from 'node:path';
/// posix.join(manifestDir, relativePart);
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
/// Import the typed refusal the guest helpers return.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     `resolve_driver_backend` wraps the shared backend refusal in this type so a plain error keeps its class,
///     and `unknown_step_refusal` builds the plain-error refusal an unknown step word earns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error("unknown step 'no-such-step'; use create, prepare, ...");
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the ordered string map the process environment is read into.
/// What:
///     `BTreeMap<String, String>` is a growable map kept in key order,
///     whose sibling `HashMap` orders its keys unpredictably;
///     the record's `environment` field holds the process variables the driver reads.
/// Why:
///     The driver reads named variables such as `MVM_BACKEND` from this map,
///     and the ordered map keeps tests' printed and constructed environments deterministic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readonly environment: ReadonlyMap<string, string>;
/// ```
use std::collections::BTreeMap;
/// Import the owned path type of the package folder.
/// What:
///     `PathBuf` is a heap-allocated owned filesystem path,
///     whose sibling `&Path` is a borrowed path the standard library functions take.
/// Why:
///     The driver config owns the package folder path for the whole run,
///     so the structure keeps it as an owned `PathBuf` rather than borrowing the caller's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readonly packageRoot: string;
/// ```
use std::path::PathBuf;

/// The host facts one driver invocation reads before its first step.
#[derive(Clone, Debug)]
pub struct CheckoutBootDriverConfig {
    /// The guest name used when no `--name` flag holds a value.
    pub default_name: String,
    /// The log folder used when no `--log-dir` flag holds a value.
    pub default_log_dir: String,
    /// The package folder the snapshot copies.
    pub package_root: PathBuf,
    /// The account home for the provider record folder.
    pub process_home: String,
    /// The process environment the driver reads.
    pub environment: BTreeMap<String, String>,
}

/// What one run names from its command line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckoutBootOptions {
    /// The step the command line names.
    pub step: String,
    /// The guest's `mvm` name.
    pub name: String,
    /// The folder this run writes its logs in.
    pub log_dir: String,
    /// Whether `all` keeps the guest for inspection.
    pub keep_guest: bool,
    /// The custom template the guest is made from.
    pub image: Option<String>,
    /// The kernel release that template boots.
    pub kernel_release: Option<String>,
}

/// The clap grammar that admits every word of this driver's command line.
#[derive(Debug, Parser)]
#[command(
    name = "check-guest-checkout-boot",
    about = "Drive one checkout boot guest step.",
    disable_help_flag = true,
    disable_version_flag = true,
    args_override_self = true
)]
struct CheckoutBootCommandLine {
    /// The step word and every word after it.
    #[arg(
        value_name = "WORDS",
        num_args = 0..,
        allow_hyphen_values = true,
        trailing_var_arg = true
    )]
    words: Vec<String>,
}

/// Pass one command line through clap's grammar and answer its words.
pub fn clap_checked_words(argv: &[String]) -> Result<Vec<String>, clap::Error> {
    let mut with_program: Vec<String> = vec![String::from("check-guest-checkout-boot")];
    with_program.extend(argv.iter().cloned());
    let parsed = CheckoutBootCommandLine::try_parse_from(with_program)?;
    return Ok(parsed.words);
}

/// Read the driver options from one command line and its two defaults.
pub fn parse_options_with_defaults(
    argv: &[String],
    default_name: &str,
    default_log_dir: &str,
) -> CheckoutBootOptions {
    let shared = guest_driver_options(argv, default_name, default_log_dir);
    let read = run_arguments(argv);
    return CheckoutBootOptions {
        step: shared.step,
        name: shared.name,
        log_dir: shared.log_dir,
        keep_guest: shared.keep_guest,
        image: read.values.get("--image").cloned(),
        kernel_release: read.values.get("--kernel-release").cloned(),
    };
}

/// Read the driver options with this package's own defaults.
pub fn parse_options(argv: &[String]) -> CheckoutBootOptions {
    let default_log_dir: String = default_log_folder();
    return parse_options_with_defaults(
        argv,
        DEFAULT_GUEST_NAME,
        default_log_dir.as_str(),
    );
}

/// The recipe's own `--image` and `--kernel-release` words,
/// in its order.
pub fn image_arguments(chosen: &CheckoutBootOptions) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    if let Some(image) = chosen.image.as_deref() {
        words.push(String::from("--image"));
        words.push(image.to_owned());
    }
    if let Some(kernel_release) = chosen.kernel_release.as_deref() {
        words.push(String::from("--kernel-release"));
        words.push(kernel_release.to_owned());
    }
    return words;
}

/// Resolve the backend from the run's `--backend` word or `MVM_BACKEND`.
pub fn resolve_driver_backend(
    argv: &[String],
    env_word: Option<&str>,
) -> Result<GuestBackend, GuestScriptRefusal> {
    let backend_word: String = guest_backend_word_of(argv);
    let raw_word: Option<&str> = if backend_word.is_empty() {
        None
    } else {
        Some(backend_word.as_str())
    };
    return match resolve_guest_backend(raw_word, env_word) {
        Ok(backend) => Ok(backend),
        Err(error) => Err(GuestScriptRefusal::plain(error.message().to_owned())),
    };
}

/// Whether one word names a step this driver's step table answers.
pub fn is_known_step(step: &str) -> bool {
    return KNOWN_STEPS.contains(&step);
}

/// The refusal an unknown step word earns.
pub fn unknown_step_refusal(step: &str) -> GuestScriptRefusal {
    return GuestScriptRefusal::plain(format!(
        "unknown step '{step}'; use {}",
        KNOWN_STEPS.join(", ")
    ));
}

/// The default host log folder when `--log-dir` is absent.
pub fn default_log_folder() -> String {
    let manifest_dir: String = env!("CARGO_MANIFEST_DIR").to_owned();
    let relative_part: String = format!("../cli/{DEFAULT_LOG_FOLDER}");
    return join_posix(&[manifest_dir, relative_part]);
}
