//! What:
//! command line options and known step words of the start-probe driver.
//! Why:
//! the driver reads the shared four flags,
//! adds `--no-build`,
//! and refuses unknown step words with the captured sentence.

/// What:
///  `DEFAULT_GUEST_NAME` is the guest name this driver uses when the command line names none,
///  and `default_log_dir` resolves the default log folder below the wrapper package
///  folder from this crate's own location.
///  Its sibling `DEFAULT_LOG_FOLDER` in the same module is that folder's relative text.
/// Why:
///  `parse_options` below passes both as the two defaults the shared options parser fills in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_GUEST_NAME, defaultLogDir } from './check-guest-start-probe-fixture.ts';
/// ```
use crate::check_guest_start_probe_fixture::{
    DEFAULT_GUEST_NAME,
    default_log_dir,
};
/// What:
///  `guest_driver_options` reads the step and the four flags every guest driver
///  shares into a `GuestDriverOptions` record,
///  and `run_arguments` reads one command line into its step,
///  flag values and bare flags,
///  which is how a driver reads a flag of its own.
///  Its sibling `flag_word` in the same module reads one named flag out of that scan.
/// Why:
///  the start-probe driver calls the first for its options,
///  and this module needs the same scan for any flag the shared options record does not hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestDriverOptions, runArguments } from '@monochromatic-dev/git-policy-cli-container-tests/guest-options-options';
/// ```
use git_policy_cli_container_tests::guest_options_options::{
    guest_driver_options,
    run_arguments,
};
/// What:
///  `GuestScriptRefusal` is the one failure type of a guest script step:
///  the sentence it carries and which error class it stands for,
///  `GuestDriverError` or a plain `Error`.
///  Its sibling `GuestScriptRefusalKind` names those two classes alone.
/// Why:
///  `unknown_step_refusal` below answers this type for a mistyped step word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-refusal';
/// ```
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
