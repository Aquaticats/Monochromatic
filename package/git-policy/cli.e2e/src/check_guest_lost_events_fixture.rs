//! What:
//!  The names,
//!  paths,
//!  time bounds and expected marker lines the lost-event guest driver and its arms share.
//! Why:
//!  The TypeScript `zed-arms.ts` and the driver hold one answer for every script and marker,
//!  and the reference capture pins every exported value.

/// Import the path types `resolved_against` normalises with.
/// What:
///     `Component` is one piece of a path (a normal name,
///     a `.`,
/// a `..` or a root),
///     `Path` is a borrowed filesystem path and `PathBuf` is an owned one;
///     the siblings a reader might expect are plain `String` and `Path::join`.
/// Why:
///     `resolved_against` joins the base and relative part into an owned `PathBuf`,
///     walks its components to drop each `..` and previous segment as Node's `resolve` does,
///     and returns the result as text with no filesystem access.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// resolve(base, relative);
/// ```
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// The guest name a run uses when the command line names none.
pub const DEFAULT_GUEST_NAME: &str = "zfs-r9-lost-event-triggers";

/// The log folder a run uses when the command line names none,
/// relative to the wrapper package folder.
pub const DEFAULT_LOG_FOLDER: &str = "target/lost-event-guest-logs";

/// The `PATH` the guest's OpenZFS 2.4.4 userspace needs,
/// shared with the adoption fixture.
pub const OPEN_ZFS_PATH: &str = crate::check_guest_adoption_fixture::OPEN_ZFS_PATH;

/// The environment variable the judge reads,
/// so it runs only in the guest the driver named.
pub const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_LOST_EVENTS_GUEST";

/// The detached script's log,
/// including both case markers and ZED's delivery trace.
pub const ARM_LOG: &str = "lost-event-arm.log";

/// The host's copy of the judge's output.
pub const JUDGE_LOG: &str = "lost-event-judge.log";

/// The exact zedlet test name the guest checks and runs.
pub const ZEDLET_TEST: &str = "zfs_lost_event_triggers_guest::zfs_lost_event_zedlet_arm";

/// The exact judge test name the guest checks and runs.
pub const JUDGE_TEST: &str = "zfs_lost_event_triggers_guest::zfs_lost_event_triggers_guest";

/// The pool the cases build,
/// which is the guest's own.
pub const POOL: &str = "zfsr9";

/// Milliseconds one case script may take,
/// shared with the adoption arm bound.
pub const ARM_BOUND_MILLISECONDS: i64 =
    crate::check_guest_adoption_fixture::ARM_TIMEOUT_MILLISECONDS;

/// Milliseconds the host waits past a bound,
/// which is the pull of the log that bound's script wrote.
pub const PULL_MARGIN_MILLISECONDS: i64 = 180_000;

/// Seconds the host gives the judge command.
pub const JUDGE_BOUND_SECONDS: i64 = 300;

/// The lines the case script must print,
/// one per claim it makes.
pub const EXPECTED_ARM_MARKERS: &[&str] = &[
    "LOST-EVENT fixture-pool=",
    "LOST-EVENT zedlet-installed=active",
    "LOST-EVENT replay=answered",
    "LOST-EVENT dropped-without-a-caller=equal",
    "LOST-EVENT dropped-with-a-caller=no-receipt",
    "LOST-EVENT overlap-deliveries=",
    "LOST-EVENT stale-receipt=replaced",
    "LOST-EVENT pending-unmount=answered",
    "LOST-EVENT cases-done",
];

/// The case markers as owned strings.
pub fn expected_arm_markers() -> Vec<String> {
    // The adoption fixture owns the shared copy of the marker list.
    return crate::check_guest_adoption_fixture::owned_markers(EXPECTED_ARM_MARKERS);
}

/// What:
///  Normalize `..` components lexically,
///  as Node's `path.resolve` does.
/// Why:
///  The default folder and archive path match the TypeScript `resolve` answers without touching the filesystem.
pub(crate) fn resolved_against(
    base: &Path,
    relative: &str,
) -> String {
    // A joined path owns its components before lexical normalization.
    let joined: PathBuf = base.join(relative);
    // The normalized path starts empty and receives every normal component.
    let mut normalized: PathBuf = PathBuf::new();
    for component in joined.components() {
        // What:
        //  A parent component removes the previous normal component,
        //  as Node's resolver does.
        // Why:
        //  The captured command arguments hold no `..` segment.
        match component {
            Component::ParentDir => {
                normalized.pop();
            }
            _ => {
                normalized.push(component.as_os_str());
            }
        }
    }
    // The owned path is returned as text, as the captured options hold.
    return normalized.to_string_lossy().into_owned();
}

/// The default log folder resolved from this crate's folder.
pub fn default_log_dir() -> String {
    // The sidecar sits beside the wrapper's package folder.
    return resolved_against(
        Path::new(env!("CARGO_MANIFEST_DIR")),
        "../cli/target/lost-event-guest-logs",
    );
}

/// The default archive path resolved from this crate's folder.
pub fn default_archive() -> String {
    // The verification archive sits under the wrapper's target folder.
    return resolved_against(
        Path::new(env!("CARGO_MANIFEST_DIR")),
        "../cli/target/verification/native-tests.tar.zst",
    );
}

/// Sidecar tests for the fixture constants.
#[cfg(test)]
#[path = "check_guest_lost_events_fixture_tests.rs"]
mod tests;
