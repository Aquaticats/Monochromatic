//! What:
//!  The adoption guest driver's command line options and recipe image words.
//! Why:
//!  The TypeScript driver reads the shared four flags through `runArguments`
//!  and adds its own template and kernel words with the same first-occurrence rule.

use crate::check_guest_adoption_fixture::{
    DEFAULT_GUEST_NAME,
    default_log_dir,
};
use git_policy_cli_container_tests::guest_options_options::{
    guest_driver_options,
    run_arguments,
};
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// The steps the adoption guest driver knows,
/// in the order its refusal lists them.
///
/// `build-add` and `build-batch` build the wrapper's tests in a guest another recipe made:
/// `package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts` starts them before its own arms.
pub const KNOWN_STEPS: [&str; 10] = [
    "create",
    "prepare",
    "build-add",
    "build-batch",
    "run",
    "sweep",
    "delegation",
    "snapdir",
    "destroy",
    "all",
];

/// What one end-to-end run names from its command line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdoptionGuestOptions {
    /// The step the command line names.
    pub step: String,
    /// The guest's `mvm` name.
    pub name: String,
    /// The folder this run writes its logs in.
    pub log_dir: String,
    /// Whether `all` keeps the guest for a person to inspect.
    pub keep_guest: bool,
    /// The custom template the guest is made from,
    /// when named.
    pub image: Option<String>,
    /// The kernel release that template boots,
    /// when named.
    pub kernel_release: Option<String>,
}

/// Read the driver options from one command line and its two defaults.
pub fn parse_options_with_defaults(
    argv: &[String],
    default_name: &str,
    default_log_dir: &str,
) -> AdoptionGuestOptions {
    let shared = guest_driver_options(argv, default_name, default_log_dir);
    let read = run_arguments(argv);
    return AdoptionGuestOptions {
        step: shared.step,
        name: shared.name,
        log_dir: shared.log_dir,
        keep_guest: shared.keep_guest,
        image: read.values.get("--image").cloned(),
        kernel_release: read.values.get("--kernel-release").cloned(),
    };
}

/// Read the driver options with this package's own defaults.
pub fn parse_options(argv: &[String]) -> AdoptionGuestOptions {
    return parse_options_with_defaults(argv, DEFAULT_GUEST_NAME, default_log_dir().as_str());
}

/// The recipe's own `--image` and `--kernel-release` words,
/// in its order.
pub fn image_arguments(chosen: &AdoptionGuestOptions) -> Vec<String> {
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

/// Whether one step word names a step this driver knows.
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
