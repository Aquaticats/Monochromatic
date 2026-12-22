//! What:
//!  The constants,
//!  markers,
//!  paths and time bounds the propagation guest driver uses.
//! Why:
//!  The TypeScript driver keeps them at the top of
//!  `e2e/propagation-step-guest.ts`,
//!  and the shared adoption fixture already owns the reused time bounds and
//!  marker helper.

/// Import the reused adoption time bounds and marker helper.
/// What:
///     These four constants and `owned_markers` are the values the TypeScript
///     propagation driver imports from `adoption-guest-arms/adoption-fixture.ts`.
/// Why:
///     The propagation driver must keep those shared bounds without copying
///     their numbers into a second fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { armTimeoutMilliseconds, buildFinishMarginMilliseconds, crateBuildTimeoutMilliseconds, finishMarginMilliseconds } from './adoption-guest-arms/adoption-fixture.ts';
/// ```
use crate::check_guest_adoption_fixture::{
    ARM_TIMEOUT_MILLISECONDS,
    BUILD_FINISH_MARGIN_MILLISECONDS,
    CRATE_BUILD_TIMEOUT_MILLISECONDS,
    FINISH_MARGIN_MILLISECONDS,
    owned_markers,
};

/// Import the shared lexical path resolver.
/// What:
///     `resolve_path` makes an absolute path and removes `.` and `..`
///     without touching the filesystem,
///     matching Node's `path.resolve`.
/// Why:
///     The TypeScript default log folder is resolved from the driver's own
///     folder,
///     so the Rust default resolves the sibling wrapper target path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use git_policy_cli_container_tests::release_smoke_paths::resolve_path;

/// Import the shared guest refusal type.
/// What:
///     `GuestScriptRefusal` carries the refusal class and sentence.
/// Why:
///     The default log folder resolver returns an I/O failure as a plain
///     refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(message);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Import path types for the manifest-based default folder.
/// What:
///     `Path` borrows the manifest folder and `PathBuf` owns the joined path.
/// Why:
///     The default log folder is joined and resolved lexically at run time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The guest name a run uses when the command line names none.
/// Why:
///  Every default CLI run names this guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_NAME = 'zfs-r6-propagation';
/// ```
pub const DEFAULT_GUEST_NAME: &str = "zfs-r6-propagation";

/// What:
///  The log folder name a run uses when the command line names none.
/// Why:
///  The operator page starts the driver with `--name zfs-r6-propagation`,
///  and the default log folder sits under the wrapper package's target
///  folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_LOG_FOLDER = 'propagation-guest-logs';
/// ```
const DEFAULT_LOG_DIRECTORY_NAME: &str = "propagation-guest-logs";

/// What:
///  Where the crate is unpacked and built inside the guest.
/// Why:
///  Both the build script and the arm script operate below this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CRATE_DIR = '/opt/git-policy-cli-propagation';
/// ```
pub const CRATE_DIRECTORY: &str = "/opt/git-policy-cli-propagation";

/// What:
///  The environment variable the arm reads so it only runs in its guest.
/// Why:
///  The arm refuses a host run without this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GUEST_VARIABLE = 'CLI_GIT_ZFS_PROPAGATION_GUEST';
/// ```
pub const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_PROPAGATION_GUEST";

/// What:
///  The pool the arm makes and destroys.
/// Why:
///  Both scripts name the pool and the arm reads its environment value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POOL = 'propagation';
/// ```
pub const POOL: &str = "propagation";

/// What:
///  The checkout path the arm mounts its dataset at.
/// Why:
///  The arm script exports this path to the guest test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECKOUT = '/root/propagation-checkout';
/// ```
pub const CHECKOUT: &str = "/root/propagation-checkout";

/// What:
///  The OpenZFS prefix the guest's recipe installs.
/// Why:
///  The arm script exports it and the OpenZFS path starts below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPENZFS_PREFIX = '/opt/openzfs-2.4.4';
/// ```
pub const OPEN_ZFS_PREFIX: &str = "/opt/openzfs-2.4.4";

/// What:
///  The name of the arm's own log inside the guest's shared folder.
/// Why:
///  The arm writes this log and the host pulls it for marker checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_LOG = 'propagation-arm.log';
/// ```
pub const ARM_LOG: &str = "propagation-arm.log";

/// What:
///  The shared-folder log name of the guest crate build.
/// Why:
///  The build step clears any earlier log and waits on this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// log: 'guest-crate-build.log'
/// ```
pub const BUILD_LOG: &str = "guest-crate-build.log";

/// What:
///  The shared-folder log name of the guest arm run.
/// Why:
///  The run step clears any earlier log and waits on this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// log: 'guest-propagation-arm.log'
/// ```
pub const ARM_RUN_LOG: &str = "guest-propagation-arm.log";

/// What:
///  The host log name recorded while pulling the arm's evidence log.
/// Why:
///  The pull writes this log beside the pulled arm log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// log: 'host-pull-propagation-arm.log'
/// ```
pub const PULL_ARM_LOG: &str = "host-pull-propagation-arm.log";

/// What:
///  How many times the package's build bound the driver's build gets.
/// Why:
///  A fresh extract recompiles workspace crates and one build took over forty
///  minutes on a loaded host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_BOUNDS = 3;
/// ```
pub const BUILD_BOUNDS: i64 = 3;

/// What:
///  Milliseconds the guest build script may take inside the guest.
/// Why:
///  The shared detached step sizes the guest's own timeout from this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// crateBuildTimeoutMilliseconds * BUILD_BOUNDS
/// ```
pub const BUILD_TIMEOUT_MILLISECONDS: i64 = CRATE_BUILD_TIMEOUT_MILLISECONDS * BUILD_BOUNDS;

/// What:
///  Milliseconds the host waits for the guest build to end.
/// Why:
///  Pulling the build log costs time past the guest's own bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (crateBuildTimeoutMilliseconds * BUILD_BOUNDS) + buildFinishMarginMilliseconds
/// ```
pub const BUILD_FINISH_TIMEOUT_MILLISECONDS: i64 =
    BUILD_TIMEOUT_MILLISECONDS + BUILD_FINISH_MARGIN_MILLISECONDS;

/// What:
///  Milliseconds the host waits for the guest arm to end.
/// Why:
///  Pulling the arm log costs time past the guest's own bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// armTimeoutMilliseconds + finishMarginMilliseconds
/// ```
pub const ARM_FINISH_TIMEOUT_MILLISECONDS: i64 =
    ARM_TIMEOUT_MILLISECONDS + FINISH_MARGIN_MILLISECONDS;

/// What:
///  The label the whole-run reporter prints in keep and no-destroy lines.
/// Why:
///  The captured whole-run cases pin this exact prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// label: 'git-policy propagation guest'
/// ```
pub const RUN_LABEL: &str = "git-policy propagation guest";

/// What:
///  The marker lines a passing propagation arm log holds.
/// Why:
///  The run step refuses a pulled log that lacks the first marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXPECTED_MARKERS = ['PROPAGATION fixture guest=', ...];
/// ```
pub const EXPECTED_MARKERS: [&str; 8] = [
    "PROPAGATION fixture guest=",
    "PROPAGATION state=shared",
    "PROPAGATION state=private",
    "PROPAGATION state=unbindable",
    "PROPAGATION state=shared+slave",
    "PROPAGATION refused=source",
    "PROPAGATION trigger arming=",
    "PROPAGATION done",
];

/// What:
///  The owned copy of the marker list the shared checker takes.
/// Why:
///  `require_markers` takes `&[String]`,
///  and the shared adoption fixture already owns the conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const markers = [...EXPECTED_MARKERS];
/// ```
pub fn expected_markers() -> Vec<String> {
    // Delegate to the reused marker list conversion.
    // Why: One helper avoids duplicating the owned copy loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...EXPECTED_MARKERS];
    // ```
    return owned_markers(EXPECTED_MARKERS.as_slice());
}

/// What:
///  The default log folder beside the wrapper package's target folder.
/// Why:
///  The TypeScript driver resolves `../target/propagation-guest-logs` from its
///  own e2e folder,
///  which is the same sibling path from this sidecar crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', 'target', 'propagation-guest-logs')
/// ```
pub fn default_log_dir() -> Result<String, GuestScriptRefusal> {
    // Join the wrapper package's target folder beside this crate.
    // Why: The manifest folder is compiled into the binary and never depends
    // on the process's current directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const joined = resolve(import.meta.dirname, '../cli/target/propagation-guest-logs');
    // ```
    let joined: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../cli/target/{DEFAULT_LOG_DIRECTORY_NAME}"));
    // Resolve the joined path lexically.
    // Why: Node's `resolve` removes `..`, and the shared resolver does the same.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolve(joined);
    // ```
    let resolved: PathBuf = match resolve_path(joined.as_path()) {
        Ok(found) => found,
        Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
    };
    // Answer the normalized folder as text.
    // Why: The shared option model holds folder text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolved;
    // ```
    return Ok(resolved.to_string_lossy().into_owned());
}

/// Sidecar tests for the propagation fixture constants.
#[cfg(test)]
#[path = "check_guest_propagation_fixture_tests.rs"]
mod tests;
