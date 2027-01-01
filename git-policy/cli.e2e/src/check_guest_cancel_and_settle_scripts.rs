//! What:
//!  The constants and script text of the guest cancel-and-settle driver,
//!  ported from `package/git-policy/cli/e2e/cancel-and-settle-commands-guest.ts`.
//! Why:
//!  The host paths,
//!  arm filters,
//!  markers,
//!  build commands and arm commands are the driver's durable inputs.
//!  Keeping them pure makes them comparable with the captured TypeScript corpus.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const CRATE_DIR = '/opt/grammar-commands';
//! ```
/// Import the borrowed and owned filesystem path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     its sibling a `String` would keep the platform separator in the path text.
/// Why:
///     the script helpers resolve the package folder from the compile-time manifest path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the shared shell quoting helper.
/// What:
///     `shell_quote` turns one script into one single-quoted shell word
///     (sibling manual escaping could disagree on embedded quotes).
/// Why:
///     The arm script quotes filters and markers exactly as the TypeScript driver did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellQuote } from '../bin/mvm-guest-command-line.ts';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::shell_quote;

/// Import the shared swap sizing used in the guest build.
/// What:
///     `SWAP_GIBIBYTES` is the guest swap file size text (`6G`);
///     a local copy could drift from the shared bounds module.
/// Why:
///     The build script's fallocate line matches the TypeScript constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SWAP_GIBIBYTES } from '../bin/mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::SWAP_GIBIBYTES;

//region Constants

/// Where the wrapper's tree is unpacked and built inside the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CRATE_DIR = '/opt/grammar-commands';
/// ```
pub const CRATE_DIR: &str = "/opt/grammar-commands";

/// Milliseconds the guest's build of the library and its tests may take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CRATE_BUILD_TIMEOUT_MS = 5_400_000;
/// ```
pub const CRATE_BUILD_TIMEOUT_MS: i64 = 5_400_000;

/// Milliseconds one arm may take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_TIMEOUT_MS = 900_000;
/// ```
pub const ARM_TIMEOUT_MS: i64 = 900_000;

/// Milliseconds the host waits past the build's bound for the status line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_FINISH_MARGIN_MS = 180_000;
/// ```
pub const BUILD_FINISH_MARGIN_MS: i64 = 180_000;

/// Milliseconds the host waits past an arm's bound for the status line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_FINISH_MARGIN_MS = 120_000;
/// ```
pub const ARM_FINISH_MARGIN_MS: i64 = 120_000;

/// The build log name inside the guest's shared folder and host log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_LOG = 'grammar-commands-build.log';
/// ```
pub const BUILD_LOG: &str = "grammar-commands-build.log";

/// The arm shell log name inside the guest's shared folder and host log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_SHELL_LOG = 'grammar-commands-arm-shell.log';
/// ```
pub const ARM_SHELL_LOG: &str = "grammar-commands-arm-shell.log";

/// The pulled arms' own output log name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_LOG = 'grammar-commands-arm.log';
/// ```
pub const ARM_LOG: &str = "grammar-commands-arm.log";

/// The host log name of the pull that fetches the arms' log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_PULL_LOG = 'host-pull-arm.log';
/// ```
pub const ARM_PULL_LOG: &str = "host-pull-arm.log";

/// The word a test binary prints when it returned without running an arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SKIP_WORD = 'SKIPPED';
/// ```
pub const SKIP_WORD: &str = "SKIPPED";

/// The nextest test names whose runs form the four arms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARMS = [...];
/// ```
pub const ARMS: [&str; 4] = [
    "the_cancel_word_refuses_a_slot_no_removal_has_touched",
    "the_settling_word_settles_a_slot_whose_clone_is_gone",
    "the_cancel_word_reverses_a_removal_a_kill_left",
    "the_unforced_removal_owes_a_mount_only_holders_clone_and_later_destroys_it",
];

/// The marker lines a passing pulled arm log must hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXPECTED_MARKERS = [...];
/// ```
pub const EXPECTED_MARKERS: [&str; 7] = [
    "GRAMMAR cancel-untouched=refused status=2",
    "GRAMMAR settling-stands=refused status=1",
    "GRAMMAR settling-gone=settled status=0",
    "GRAMMAR cancel-killed-removal=reversed status=0",
    "GRAMMAR owed-removal=owed status=0",
    "GRAMMAR owed-destroyed=gone status=0",
    "GRAMMAR done",
];

/// The ZFS pool every arm builds and destroys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POOL = 'zfsgrammarcommands';
/// ```
pub const POOL: &str = "zfsgrammarcommands";

/// The folder holding the pool image and the design's checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXTURE_ROOT = '/var/lib/zfs-grammar-commands-fixture';
/// ```
pub const FIXTURE_ROOT: &str = "/var/lib/zfs-grammar-commands-fixture";

/// The checkout path the design's layout mounts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECKOUT = `${FIXTURE_ROOT}/checkout`;
/// ```
pub const CHECKOUT: &str = "/var/lib/zfs-grammar-commands-fixture/checkout";

/// The OpenZFS prefix the guest recipe installs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPENZFS_PREFIX = '/opt/openzfs-2.4.4';
/// ```
pub const OPENZFS_PREFIX: &str = "/opt/openzfs-2.4.4";

/// The `PATH` the guest's OpenZFS userspace needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPENZFS_PATH = `${OPENZFS_PREFIX}/sbin:${OPENZFS_PREFIX}/bin:...`;
/// ```
pub const OPENZFS_PATH: &str = "/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin";

/// The guest name a run takes when the command line names none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_GUEST_NAME = 'zfs-r2-grammar-commands';
/// ```
pub const DEFAULT_GUEST_NAME: &str = "zfs-r2-grammar-commands";

/// The log folder name a run takes when no `--log-dir` is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_LOG_DIRECTORY_NAME = 'grammar-commands-guest-logs';
/// ```
pub const DEFAULT_LOG_DIRECTORY_NAME: &str = "grammar-commands-guest-logs";

//endregion Constants

//region Paths and scripts

/// Resolve the package folder above this workspace from its compile-time manifest directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '../../..');
/// ```
pub fn package_root_from_manifest(manifest_dir: &Path) -> Result<PathBuf, String> {
    // Walk two levels above `package/git-policy/cli.e2e` to reach the repository's `package` folder.
    return match manifest_dir.ancestors().nth(2) {
        Some(found) => Ok(found.to_path_buf()),
        None => Err(String::from(
            "the package folder above this crate could not be found",
        )),
    };
}

/// The default log folder resolved relative to the repository's package folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', 'target', 'grammar-commands-guest-logs');
/// ```
pub fn default_log_dir(package_root: &Path) -> String {
    // Join the wrapper package's build target folder and the driver's log name.
    let folder: PathBuf = package_root
        .join("git-policy/cli/target")
        .join(DEFAULT_LOG_DIRECTORY_NAME);
    return folder.to_string_lossy().into_owned();
}

/// The ZFS binding's guest recipe driver path below the repository's package folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', '..', '..', 'zfs', 'request-to-openzfs-kernel-device', 'e2e', 'run-fixture.ts');
/// ```
pub fn guest_recipe_driver_path(package_root: &Path) -> PathBuf {
    // Keep the recipe in the ZFS binding's package beside the Git policy packages.
    return package_root.join("zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts");
}

/// The script the guest runs to unpack and build the library and test binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// buildScript().join('\n');
/// ```
pub fn build_script() -> String {
    // Build the lines exactly in the order the TypeScript driver runs them.
    let lines: [String; 13] = [
        String::from("set -eu"),
        String::from("test -f /mnt/shared/subject.tar.gz"),
        String::from("cp /mnt/shared/subject.tar.gz /root/subject.tar.gz"),
        format!("rm --recursive --force {CRATE_DIR}"),
        format!("mkdir --parents {CRATE_DIR}"),
        format!("tar --extract --gzip --file /root/subject.tar.gz --directory {CRATE_DIR}"),
        format!("cd {CRATE_DIR}/package/git-policy/cli"),
        String::from("export PATH=/root/.cargo/bin:$PATH"),
        String::from("df --human-readable / /mnt/shared"),
        String::from("free"),
        format!(
            "if ! swapon --show | grep --quiet /swapfile; then fallocate --length {SWAP_GIBIBYTES} /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi"
        ),
        String::from("free"),
        String::from(
            "cargo build --release --test native_binary --locked --features test-only-switches --jobs 1",
        ),
    ];
    return lines.join("\n");
}

/// The script the guest runs to execute all four arms and judge their pulled log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// armScript({ name }).join('\n');
/// ```
pub fn arm_script(name: &str) -> String {
    // Start with the environment and fixture setup lines shared by every arm run.
    let mut lines: Vec<String> = Vec::new();
    lines.push(String::from("set -eu"));
    lines.push(format!("export PATH={OPENZFS_PATH}:/root/.cargo/bin:$PATH"));
    lines.push(format!("export CLI_GIT_ZFS_GRAMMAR_GUEST={name}"));
    lines.push(format!("export CLI_GIT_ZFS_GRAMMAR_POOL={POOL}"));
    lines.push(format!(
        "export CLI_GIT_ZFS_GRAMMAR_SBIN={OPENZFS_PREFIX}/sbin"
    ));
    lines.push(format!("export CLI_GIT_ZFS_GRAMMAR_CHECKOUT={CHECKOUT}"));
    lines.push(format!("mkdir --parents {FIXTURE_ROOT}"));
    lines.push(format!(
        "if ! zpool list -H -o name {POOL} > /dev/null 2>&1; then"
    ));
    lines.push(format!("  truncate --size 1G {FIXTURE_ROOT}/pool.img"));
    lines.push(format!(
        "  zpool create -f -O mountpoint=none {POOL} {FIXTURE_ROOT}/pool.img"
    ));
    lines.push(String::from("fi"));
    lines.push(format!("cd {CRATE_DIR}/package/git-policy/cli"));
    lines.push(format!(": > /root/{ARM_LOG}"));
    lines.push(String::from("status=0"));
    // Add one nextest run per arm, each keeping a failure rather than ending early.
    for arm in ARMS {
        // Quote the nextest filterset and the echo word the same way TypeScript does.
        let filter: String = shell_quote(format!("test({arm})").as_str());
        let failed: String = shell_quote(format!("the arm {arm} failed").as_str());
        lines.push(format!(
            "if ! cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --status-level fail --filterset {filter} >> /root/{ARM_LOG} 2>&1; then echo {failed}; status=1; fi"
        ));
    }
    lines.push(format!("cp /root/{ARM_LOG} /mnt/shared/{ARM_LOG} || true"));
    lines.push(format!("tail --lines=120 /root/{ARM_LOG}"));
    lines.push(String::from("test \"$status\" = 0"));
    lines.push(format!(
        "if grep --quiet '^{SKIP_WORD}' /root/{ARM_LOG}; then echo 'an arm returned without running'; exit 1; fi"
    ));
    // Require every marker line with fixed-string matching.
    for marker in EXPECTED_MARKERS {
        let quoted: String = shell_quote(marker);
        lines.push(format!(
            "grep --quiet --fixed-strings {quoted} /root/{ARM_LOG}"
        ));
    }
    lines.push(format!("cp /root/{ARM_LOG} /mnt/shared/{ARM_LOG}"));
    lines.push(format!("zpool destroy -f {POOL} 2>/dev/null || true"));
    lines.push(format!(
        "rm --force {FIXTURE_ROOT}/pool.img 2>/dev/null || true"
    ));
    return lines.join("\n");
}

/// Own the expected marker texts as the shared marker check expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...EXPECTED_MARKERS];
/// ```
pub fn expected_markers() -> Vec<String> {
    // Copy each static marker into an owned String for the shared checker.
    return EXPECTED_MARKERS
        .iter()
        .map(|marker| return (*marker).to_owned())
        .collect();
}

//endregion Paths and scripts
