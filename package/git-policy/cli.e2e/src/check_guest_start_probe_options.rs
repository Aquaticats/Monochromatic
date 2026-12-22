//! What:
//! command line options and known step words of the start-probe driver.
//! Why:
//! the driver reads the shared four flags,
//! adds `--no-build`,
//! and refuses unknown step words with the captured sentence.

use crate::check_guest_start_probe_fixture::{
    DEFAULT_GUEST_NAME,
    default_log_dir,
};
use git_policy_cli_container_tests::guest_options_options::{
    guest_driver_options,
    run_arguments,
};
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Steps the start-probe driver knows,
/// in refusal order.
pub const KNOWN_STEPS: [&str; 17] = [
    "create",
    "prepare",
    "red",
    "probe-dataset",
    "green",
    "no-configuration",
    "m1-key",
    "m1-read-write",
    "m2-controls",
    "m3-kill",
    "m7-scan",
    "m9-busy",
    "gate-skip",
    "timings",
    "timings-boot-first",
    "destroy",
    "all",
];

/// One start-probe driver command line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StartProbeOptions {
    /// Step the command line names.
    pub step: String,
    /// Guest `mvm` name.
    pub name: String,
    /// Folder this run writes logs in.
    pub log_dir: String,
    /// Whether `all` keeps the guest for inspection.
    pub keep_guest: bool,
    /// Whether an arm step skips the guest crate build.
    pub no_build: bool,
}

/// Read the driver options from argv and two defaults.
pub fn parse_options_with_defaults(
    argv: &[String],
    default_name: &str,
    default_log_dir: &str,
) -> StartProbeOptions {
    let shared = guest_driver_options(argv, default_name, default_log_dir);
    let read = run_arguments(argv);
    return StartProbeOptions {
        step: shared.step,
        name: shared.name,
        log_dir: shared.log_dir,
        keep_guest: shared.keep_guest,
        no_build: read.flags.contains("--no-build"),
    };
}

/// Read the driver options with this package's own defaults.
pub fn parse_options(argv: &[String]) -> StartProbeOptions {
    return parse_options_with_defaults(argv, DEFAULT_GUEST_NAME, default_log_dir().as_str());
}

/// Whether one word names a step this driver knows.
pub fn is_known_step(step: &str) -> bool {
    return KNOWN_STEPS.contains(&step);
}

/// The plain Error refusal an unknown step word earns.
pub fn unknown_step_refusal(step: &str) -> GuestScriptRefusal {
    return GuestScriptRefusal::plain(format!(
        "unknown step '{step}'; use {}",
        KNOWN_STEPS.join(", ")
    ));
}
