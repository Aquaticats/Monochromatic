//! What:
//! fixed names,
//! paths,
//! bounds,
//! markers and log readers of the start-probe guest driver.
//! Why:
//! the driver,
//! arms and their tests read one declaration per value captured from `e2e/start-probe-arms/probe-fixture.ts`.

/// What:
///  `trim_javascript` removes leading and trailing whitespace exactly as JavaScript's `String.prototype.trim` does,
///  including the line-break and no-break-space characters JS counts.
///  Its sibling in the same crate is `trim_javascript_end`,
///  which trims only the end of a string.
/// Why:
///  the build-log tail reader below uses it to tell whether a line is the `DONE=` status line,
///  ignoring leading whitespace the way the TypeScript reader's trim did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { trimJavascript } from '@monochromatic-dev/git-policy-cli';
/// ```
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::text_operations_like_javascript::trim_javascript;
/// What:
///  `DoneStatus` is the ending a detached guest script reported,
///  either `Ended` with the digits after its first valid `DONE=` line or `WithoutStatus` when no such line is present.
///  Its sibling function `done_status_of` reads that status from a log's text.
/// Why:
///  `guest_build_end_of` below turns this status into the guest build's ended or failed outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DoneStatus, doneStatusOf } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-script-text';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::{
    DoneStatus,
    done_status_of,
};
/// What:
///  `Path` is a borrowed filesystem path slice,
///  `PathBuf` is an owned growable path,
///  and `Component` is one piece of a walked path,
///  such as a normal name or `..`.
///  Their sibling `String` is plain text with no path rules.
/// Why:
///  the default log folder and the package root below are resolved lexically by walking a joined path's components,
///  which is how Node's `path.resolve` handles `..`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve, type Path } from 'node:path';
/// ```
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// Default guest name when the command line names none.
pub const DEFAULT_GUEST_NAME: &str = "git-policy-start-probe";

/// Default log folder below the wrapper package folder.
pub const DEFAULT_LOG_FOLDER: &str = "target/start-probe-guest-logs";

/// Guest folder where the crate is built.
pub const CRATE_DIRECTORY: &str = "/opt/git-policy-cli-start-probe";

/// The installed release handler words that select the start-probe mode.
pub const HANDLER: &str = concat!(
    "/opt/git-policy-cli-start-probe/package/git-policy/cli/target/release/",
    "monochromatic-git-policy-cli monochromatic-git-policy-cli zfs-root"
);

/// The raised-deadline build handler words.
pub const RAISED_DEADLINE_HANDLER: &str = concat!(
    "/opt/git-policy-cli-start-probe/package/git-policy/cli/target/raised-deadline/release/",
    "monochromatic-git-policy-cli monochromatic-git-policy-cli zfs-root"
);

/// The record the probe writes and arms read.
pub const RECORD: &str = "/run/git-worktree-clone-mount-probe/result";

/// The probe dataset the design names.
pub const PROBE_DATASET: &str = "zpcachyos/nosnap/git-worktree-probe";

/// The fixture's encrypted dataset.
pub const PROBE_ENCRYPTED: &str = "zpcachyos/nosnap/git-worktree-probe-encrypted";

/// The passphrase file of the encrypted fixture dataset.
pub const PROBE_KEY_FILE: &str = "/root/git-worktree-probe-key";

/// The file-backed fixture pool.
pub const POOL: &str = "zpcachyos";

/// The pool image path inside the guest.
pub const POOL_IMAGE: &str = "/var/lib/zfs-probe-pool.img";

/// The pool image size.
pub const POOL_IMAGE_SIZE: &str = "1G";

/// The wrapper configuration path.
pub const CONFIGURATION: &str =
    "/etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc";

/// The managed account the configuration pins.
pub const ACCOUNT: &str = "ubuntu";

/// The checkout path the configuration pins.
pub const CHECKOUT: &str = "/var/lib/git-worktree-probe-checkout";

/// The prefix of the guest OpenZFS 2.4.4 userspace.
pub const OPEN_ZFS_PREFIX: &str = "/opt/openzfs-2.4.4";

/// The guest `PATH` OpenZFS needs.
pub const OPEN_ZFS_PATH: &str = concat!(
    "/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:",
    "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
);

/// Milliseconds the guest crate build may take.
pub const CRATE_BUILD_TIMEOUT_MILLISECONDS: i64 = 2_400_000;

/// Milliseconds the host waits past the crate build bound.
pub const BUILD_FINISH_MARGIN_MILLISECONDS: i64 = 180_000;

/// How many build-log lines a refusal carries.
pub const TAIL_LINE_COUNT: usize = 12;

/// Milliseconds one probe arm may take.
pub const ARM_TIMEOUT_MILLISECONDS: i64 = 900_000;

/// Milliseconds the kill matrix and timing arm may take.
pub const LONG_ARM_TIMEOUT_MILLISECONDS: i64 = 1_500_000;

/// Log name of the red arm.
pub const RED_LOG: &str = "guest-red.log";

/// Log name of the probe-dataset arm.
pub const PROBE_DATASET_LOG: &str = "guest-probe-dataset.log";

/// Log name of the green arm.
pub const GREEN_LOG: &str = "guest-green.log";

/// Log name of the no-configuration arm.
pub const NO_CONFIGURATION_LOG: &str = "guest-no-configuration.log";

/// Log name of the M1 key arm.
pub const M1_KEY_LOG: &str = "guest-m1-key.log";

/// Log name of the M1 read-write arm.
pub const M1_READ_WRITE_LOG: &str = "guest-m1-read-write.log";

/// Log name of the M2 controls arm.
pub const M2_CONTROLS_LOG: &str = "guest-m2-controls.log";

/// Log name of the M3 kill arm.
pub const M3_KILL_LOG: &str = "guest-m3-kill.log";

/// Log name of the M7 scan arm.
pub const M7_SCAN_LOG: &str = "guest-m7-scan.log";

/// Log name of the M9 busy arm.
pub const M9_BUSY_LOG: &str = "guest-m9-busy.log";

/// Log name of the gate skip arm.
pub const GATE_SKIP_LOG: &str = "guest-skip.log";

/// Log name of the timings arm.
pub const TIMINGS_LOG: &str = "guest-timings.log";

/// Log name of the boot-first timing arm.
pub const TIMINGS_BOOT_FIRST_LOG: &str = "guest-timings-boot-first.log";

/// Log name of the detached crate build.
pub const BUILD_LOG: &str = "guest-crate-build.log";

/// Reboot poll attempts.
pub const REBOOT_POLLS: usize = 180;

/// Milliseconds one reboot poll may take.
pub const REBOOT_POLL_TIMEOUT_MILLISECONDS: i64 = 10_000;

/// Milliseconds between two reboot polls.
pub const REBOOT_POLL_PAUSE_MILLISECONDS: i64 = 1_000;

/// Milliseconds the reboot command may take.
pub const REBOOT_TIMEOUT_MILLISECONDS: i64 = 60_000;

/// Lines a green run must find.
pub const GREEN_MARKERS: [&str; 14] = [
    "PROBE verdict passed",
    "PROBE attach passed",
    "PROBE host table unchanged",
    "PROBE source absent afterwards",
    "PROBE refused step attach-place errno EPERM",
    "PROBE timed-out in flight unmount",
    "PROBE killed mode left a started record",
    "PROBE held source not exercised",
    "PROBE absent source recorded",
    "PROBE txg window clean",
    "PROBE scan saw the worker and the holder",
    "PROBE scan saw the worker alone",
    "PROBE refusal controls refused",
    "GREEN done",
];

/// Lines a no-configuration run must find.
pub const NO_CONFIGURATION_MARKERS: [&str; 6] = [
    "NO-CONFIGURATION passed-with-no-file",
    "NO-CONFIGURATION source-is-the-designs-name",
    "NO-CONFIGURATION absent-dataset-blocks",
    "NO-CONFIGURATION absent-dataset-names-its-cause",
    "NO-CONFIGURATION absent-dataset-names-the-setup-commands",
    "NO-CONFIGURATION done",
];

/// Shell assertion shared by the M1 controls.
pub const RECORD_LINE_ASSERTION: [&str; 8] = [
    "check() {",
    "  if ! grep --quiet --fixed-strings \"$1\" \"$2\"; then",
    "    echo \"MISSING $1 in $2\"",
    "    cat \"$2\"",
    "    exit 1",
    "  fi",
    "  echo \"M1 $3\"",
    "}",
];

/// How one guest build ended.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GuestBuildEnd {
    /// The log named zero.
    Ended,
    /// The log named another status or no status.
    Failed {
        /// Status word a refusal shows.
        status: String,
        /// Last log lines before the status line.
        tail: Vec<String>,
    },
}

/// Copy one static marker list into owned strings.
pub fn owned_markers(markers: &[&str]) -> Vec<String> {
    let mut owned: Vec<String> = Vec::with_capacity(markers.len());
    for marker in markers {
        owned.push((*marker).to_owned());
    }
    return owned;
}

/// The green markers as owned strings.
pub fn green_markers() -> Vec<String> {
    return owned_markers(&GREEN_MARKERS);
}

/// The no-configuration markers as owned strings.
pub fn no_configuration_markers() -> Vec<String> {
    return owned_markers(&NO_CONFIGURATION_MARKERS);
}

/// The last non-status lines of a build log,
/// up to the tail bound.
pub fn log_tail_of(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() || trim_javascript(line).starts_with("DONE=") {
            continue;
        }
        lines.push(line.to_owned());
    }
    let keep_from: usize = lines.len().saturating_sub(TAIL_LINE_COUNT);
    return lines[keep_from..].to_vec();
}

/// Read how one guest build ended from its pulled log.
pub fn guest_build_end_of(text: &str) -> GuestBuildEnd {
    return match done_status_of(text) {
        DoneStatus::Ended(status) if status == "0" => GuestBuildEnd::Ended,
        DoneStatus::Ended(status) => GuestBuildEnd::Failed {
            status,
            tail: log_tail_of(text),
        },
        DoneStatus::WithoutStatus => GuestBuildEnd::Failed {
            status: String::from("without a status"),
            tail: log_tail_of(text),
        },
    };
}

/// Normalize `..` components lexically,
/// as Node's `path.resolve` does.
fn resolved_against(
    base: &Path,
    relative: &str,
) -> String {
    let joined: PathBuf = base.join(relative);
    let mut normalized: PathBuf = PathBuf::new();
    for component in joined.components() {
        match component {
            Component::ParentDir => {
                normalized.pop();
            }
            _ => {
                normalized.push(component.as_os_str());
            }
        }
    }
    return normalized.to_string_lossy().into_owned();
}

/// Default log folder resolved from this crate's folder.
pub fn default_log_dir() -> String {
    return resolved_against(
        Path::new(env!("CARGO_MANIFEST_DIR")),
        "../cli/target/start-probe-guest-logs",
    );
}

/// The repository package root above this sidecar crate.
pub fn checkout_package_root() -> PathBuf {
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    return match manifest.ancestors().nth(2) {
        Some(root) => root.to_path_buf(),
        None => manifest.to_path_buf(),
    };
}
