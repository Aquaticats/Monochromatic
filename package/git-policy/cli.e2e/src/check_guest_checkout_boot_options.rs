//! What:
//!  The checkout boot driver's command line,
//!  defaults,
//!  backend resolution and recipe image words.
//! Why:
//!  The TypeScript driver scans one step word,
//!  the shared four flags and its own `--image` and `--kernel-release`,
//!  first occurrence winning and unknown flags ignored.
//!  Clap still admits the command line through one grammar,
//!  as the ported
//!  adoption CLI does,
//!  while the captured scan decides the values.

use crate::check_guest_checkout_boot_constants::{
    DEFAULT_GUEST_NAME,
    DEFAULT_LOG_FOLDER,
    KNOWN_STEPS,
};
use clap::Parser;
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_backend_resolution::{
    guest_backend_word_of,
    resolve_guest_backend,
};
use git_policy_cli_container_tests::guest_options_options::{
    guest_driver_options,
    run_arguments,
};
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use std::collections::BTreeMap;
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
