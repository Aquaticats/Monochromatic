//! What:
//!  The lost-event guest driver's command line options and step words.
//! Why:
//!  The TypeScript driver reads the shared four flags through `runArguments`
//!  and adds its own `--test-archive` word with the same first-occurrence
//!  rule.

use crate::check_guest_lost_events_fixture::{
    DEFAULT_GUEST_NAME,
    default_archive,
    default_log_dir,
};
use git_policy_cli_container_tests::guest_options_options::{
    guest_driver_options,
    run_arguments,
};
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// The steps the lost-event driver knows,
/// in the order its refusal lists them.
pub const KNOWN_STEPS: [&str; 7] = [
    "create",
    "prepare",
    "check",
    "arms",
    "judge",
    "destroy",
    "all",
];

/// What one lost-event guest run names from its command line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LostEventGuestOptions {
    /// The step the command line names.
    pub step: String,
    /// The trusted native test archive to check before the run needs a
    /// machine.
    pub archive: String,
    /// The guest's `mvm` name.
    pub name: String,
    /// The folder this run writes its logs in.
    pub log_dir: String,
    /// Whether `all` keeps the guest for a person to inspect.
    pub keep_guest: bool,
}

/// Read the driver options from one command line and its four defaults.
pub fn parse_options_with_defaults(
    argv: &[String],
    default_name: &str,
    default_log_folder: &str,
    default_test_archive: &str,
) -> LostEventGuestOptions {
    // The shared scanner reads step, name, log folder and keep flag.
    let shared = guest_driver_options(argv, default_name, default_log_folder);
    // The same scan carries the driver's own archive word.
    let read = run_arguments(argv);
    // The archive flag falls back to the package's default archive.
    let archive: String = match read.values.get("--test-archive") {
        Some(found) => found.clone(),
        None => default_test_archive.to_owned(),
    };
    return LostEventGuestOptions {
        step: shared.step,
        archive,
        name: shared.name,
        log_dir: shared.log_dir,
        keep_guest: shared.keep_guest,
    };
}

/// Read the driver options with this package's own defaults.
pub fn parse_options(argv: &[String]) -> LostEventGuestOptions {
    // The defaults resolve from the sidecar's folder, as the entry does.
    return parse_options_with_defaults(
        argv,
        DEFAULT_GUEST_NAME,
        default_log_dir().as_str(),
        default_archive().as_str(),
    );
}

/// Whether one step word names a step this driver knows.
pub fn is_known_step(step: &str) -> bool {
    return KNOWN_STEPS.contains(&step);
}

/// The refusal an unknown step word earns.
pub fn unknown_step_refusal(step: &str) -> GuestScriptRefusal {
    // The refusal lists every known step in driver order, with no quotes.
    return GuestScriptRefusal::plain(format!(
        "unknown step {step}; the steps are {}",
        KNOWN_STEPS.join(", ")
    ));
}
