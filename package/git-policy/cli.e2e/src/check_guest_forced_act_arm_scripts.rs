//! The forced-act arm scripts run inside the guest.
//!
//! What:
//!  Builds the arm script and the release-phase script that unpack the pushed
//!  libtest binary and run their own test sets.
//! Why:
//!  No guest compiles the crate:
//!  both scripts start the binary the host built,
//!  refuse a returning arm,
//!  grep every marker and copy their log to the shared folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! armScript({ name, markers });
//! releaseArmScript({ name, markers });
//! ```

/// Import the guest path of the pushed libtest archive.
/// What:
///     `LIBTEST_ARCHIVE_IN_THE_GUEST` is where the host's `mvm push` leaves the gzipped archive of the forced-act test
///     binary in the guest's shared folder.
/// Why:
///     `unpack_lines` extracts that archive into the binary's guest folder before either script runs the binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LIBTEST_ARCHIVE_IN_THE_GUEST } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::LIBTEST_ARCHIVE_IN_THE_GUEST;
/// Import the guest path of the unpacked libtest binary.
/// What:
///     `LIBTEST_BINARY_IN_THE_GUEST` is the executable inside the guest's build folder that the scripts start
///     directly,
///     without compiling anything inside the guest.
/// Why:
///     Both scripts run their test sets by starting this binary by its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LIBTEST_BINARY_IN_THE_GUEST } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::LIBTEST_BINARY_IN_THE_GUEST;
/// Import the guest folder the libtest archive is unpacked into.
/// What:
///     `LIBTEST_FOLDER_IN_THE_GUEST` is the guest directory that `unpack_lines` empties and recreates before
///     extracting the archive.
/// Why:
///     Both scripts remove their old binary folder and unpack into this same path before running the binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LIBTEST_FOLDER_IN_THE_GUEST } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::LIBTEST_FOLDER_IN_THE_GUEST;
/// Import the shell word quoter.
/// What:
///     `shell_quote` wraps a text in single quotes and turns each inner single quote into `'\''`,
///     so a shell reads the text as one word.
/// Why:
///     `marker_grep_lines` quotes each marker before passing it to `grep --fixed-strings`,
///     because a marker holds spaces and `=`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellQuote } from './mvm-guest-command-line.ts';
/// ```
use git_policy_cli_container_tests::guest_options_command_line::shell_quote;

/// The pool the arm builds and destroys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const POOL = 'forcedact';
/// ```
pub const POOL: &str = "forcedact";

/// The folder the pool's image lives under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const FIXTURE_ROOT = '/var/lib/forced-act-fixture';
/// ```
pub const FIXTURE_ROOT: &str = "/var/lib/forced-act-fixture";

/// The OpenZFS 2.4.4 prefix the guest's recipe installs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const OPENZFS_PREFIX = '/opt/openzfs-2.4.4';
/// ```
pub const OPENZFS_PREFIX: &str = "/opt/openzfs-2.4.4";

/// The `PATH` the guest's OpenZFS userspace needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPENZFS_PATH = `${OPENZFS_PREFIX}/sbin:${OPENZFS_PREFIX}/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;
/// ```
const OPENZFS_PATH: &str = "/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin";

/// The environment variable naming the guest the arm may run in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GUEST_VARIABLE = 'CLI_GIT_ZFS_FORCED_ACT_GUEST';
/// ```
const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_FORCED_ACT_GUEST";

/// The arm's own log inside the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const ARM_LOG = '/root/forced-act-arm.log';
/// ```
pub const ARM_LOG: &str = "/root/forced-act-arm.log";

/// The `release-*` phases' own log inside the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const RELEASE_LOG = '/root/forced-act-release.log';
/// ```
pub const RELEASE_LOG: &str = "/root/forced-act-release.log";

/// The journal socket the guest arm names for its test-only switch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'export CLI_GIT_TEST_ONLY_JOURNAL_SOCKET=/run/systemd/journal/socket';
/// ```
const JOURNAL_SOCKET_LINE: &str =
    "export CLI_GIT_TEST_ONLY_JOURNAL_SOCKET=/run/systemd/journal/socket";

/// Build the guest's own arm script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// armScript({ name, markers });
/// ```
pub fn arm_script(
    name: &str,
    markers: &[&str],
) -> String {
    // Start with the shell options, the PATH and the four fixture variables.
    let mut lines: Vec<String> = common_environment_lines(name);
    // Remove the previous libtest folder and unpack this round's archive into it.
    lines.extend(unpack_lines());
    // Clean the fixture mount and pool an interrupted earlier arm may leave.
    lines.push(String::from(
        "nsenter --target 1 --mount -- umount /var/lib/forced-act-fixture/checkout 2>/dev/null || true",
    ));
    lines.push(String::from(
        "zpool destroy -f forcedact 2>/dev/null || true",
    ));
    // Start the account's user manager, wait for it and prove it is active.
    lines.push(String::from("loginctl enable-linger root"));
    lines.push(String::from(
        "for look in $(seq 1 120); do if systemctl is-active --quiet user@0.service; then break; fi; sleep 0.5; done",
    ));
    lines.push(String::from("systemctl is-active user@0.service"));
    // Run the pushed binary's forced-act arm test and keep its status whole.
    lines.push(format!(
        "if {LIBTEST_BINARY_IN_THE_GUEST} the_forced_act_guest_arm_tests --include-ignored --nocapture > {ARM_LOG} 2>&1; then status=0; else status=$?; fi"
    ));
    lines.push(format!("tail --lines=60 {ARM_LOG}"));
    lines.push(String::from("test \"$status\" = 0"));
    // A returning arm is not a passing arm, so refuse a SKIPPED line.
    lines.push(format!(
        "if grep --quiet '^SKIPPED' {ARM_LOG}; then echo 'the arm returned without running'; exit 1; fi"
    ));
    lines.extend(marker_grep_lines(markers, ARM_LOG));
    lines.push(format!("cp {ARM_LOG} /mnt/shared/forced-act-arm.log"));
    lines.push(String::from("loginctl disable-linger root"));
    lines.push(String::from(
        "zpool destroy -f forcedact 2>/dev/null || true",
    ));
    lines.push(String::from(
        "rm --force /var/lib/forced-act-fixture/pool.img 2>/dev/null || true",
    ));
    return lines.join("\n");
}

/// Build the guest's own script for the `release-*` phases alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// releaseArmScript({ name, markers });
/// ```
pub fn release_arm_script(
    name: &str,
    markers: &[&str],
) -> String {
    // Start with the same environment and unpack steps as the arm.
    let mut lines: Vec<String> = common_environment_lines(name);
    lines.extend(unpack_lines());
    lines.push(String::from(
        "nsenter --target 1 --mount -- umount /var/lib/forced-act-fixture/checkout 2>/dev/null || true",
    ));
    lines.push(String::from(
        "zpool destroy -f forcedact 2>/dev/null || true",
    ));
    // Run the binary's release test set and keep its status whole.
    lines.push(format!(
        "if {LIBTEST_BINARY_IN_THE_GUEST} the_forced_act_guest_arm_release_tests --include-ignored --nocapture > {RELEASE_LOG} 2>&1; then status=0; else status=$?; fi"
    ));
    lines.push(format!("tail --lines=60 {RELEASE_LOG}"));
    lines.push(String::from("test \"$status\" = 0"));
    // Refuse a phase set that returned without running.
    lines.push(format!(
        "if grep --quiet '^SKIPPED' {RELEASE_LOG}; then echo 'the phase returned without running'; exit 1; fi"
    ));
    lines.extend(marker_grep_lines(markers, RELEASE_LOG));
    lines.push(format!(
        "cp {RELEASE_LOG} /mnt/shared/forced-act-release.log"
    ));
    lines.push(String::from(
        "zpool destroy -f forcedact 2>/dev/null || true",
    ));
    lines.push(String::from(
        "rm --force /var/lib/forced-act-fixture/pool.img 2>/dev/null || true",
    ));
    return lines.join("\n");
}

/// The shell environment lines both scripts share.
fn common_environment_lines(name: &str) -> Vec<String> {
    return vec![
        String::from("set -eu"),
        format!("export PATH={OPENZFS_PATH}:/root/.cargo/bin:$PATH"),
        format!("export {GUEST_VARIABLE}={name}"),
        format!("export CLI_GIT_ZFS_FORCED_ACT_POOL={POOL}"),
        format!("export CLI_GIT_ZFS_FORCED_ACT_PREFIX={OPENZFS_PREFIX}"),
        format!("export CLI_GIT_ZFS_FORCED_ACT_ROOT={FIXTURE_ROOT}"),
        String::from(JOURNAL_SOCKET_LINE),
    ];
}

/// The lines that unpack the pushed libtest archive into its guest folder.
fn unpack_lines() -> Vec<String> {
    return vec![
        format!("rm --recursive --force {LIBTEST_FOLDER_IN_THE_GUEST}"),
        format!("mkdir --parents {LIBTEST_FOLDER_IN_THE_GUEST}"),
        format!(
            "tar --extract --gzip --file {LIBTEST_ARCHIVE_IN_THE_GUEST} --directory {LIBTEST_FOLDER_IN_THE_GUEST}"
        ),
    ];
}

/// One literal marker grep per marker,
/// against the named guest log.
fn marker_grep_lines(
    markers: &[&str],
    log: &str,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for marker in markers {
        // Quote the marker as one shell word because it holds spaces and `=`.
        lines.push(format!(
            "grep --quiet --fixed-strings {} {log}",
            shell_quote(marker)
        ));
    }
    return lines;
}
