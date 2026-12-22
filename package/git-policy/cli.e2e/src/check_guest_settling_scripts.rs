//! What:
//!  The constants,
//!  guest shell scripts,
//!  log names and evidence markers of the
//!  settling-command guest driver.
//! Why:
//!  The TypeScript driver builds its build and arm scripts from fixed bounds
//!  and paths,
//!  then judges the pulled arm log by its markers and skip line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const build = [...].join('\n');
//! const arm = [...].join('\n');
//! ```

/// Import the shared swap size for the guest's build script.
/// What:
///     `SWAP_GIBIBYTES` is the existing guest memory bound.
/// Why:
///     The settling build uses the same swap file size as every guest driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SWAP_GIBIBYTES } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::SWAP_GIBIBYTES;

/// Import the shared shell quoting helper.
/// What:
///     `shell_quote` turns one script or marker into a single shell word.
/// Why:
///     The arm script greps each marker through the guest's own shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellQuote } from './mvm-guest-command-line.ts';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::shell_quote;

/// Where the wrapper's tree is unpacked and built inside the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CRATE_DIR = '/opt/settling-command';
/// ```
pub const CRATE_DIR: &str = "/opt/settling-command";

/// Milliseconds the guest's build of the library and its tests may take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CRATE_BUILD_TIMEOUT_MS = 2_400_000;
/// ```
pub const CRATE_BUILD_TIMEOUT_MS: i64 = 2_400_000;

/// Milliseconds the guest arm may take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_TIMEOUT_MS = 900_000;
/// ```
pub const ARM_TIMEOUT_MS: i64 = 900_000;

/// Milliseconds the host waits past the build bound for the status line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_FINISH_MARGIN_MS = 180_000;
/// ```
pub const BUILD_FINISH_MARGIN_MS: i64 = 180_000;

/// Milliseconds the host waits past the arm bound for the status line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_FINISH_MARGIN_MS = 120_000;
/// ```
pub const ARM_FINISH_MARGIN_MS: i64 = 120_000;

/// The environment variable the arm reads so it never opens the host device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GUEST_VARIABLE = 'CLI_GIT_ZFS_SETTLING_GUEST';
/// ```
pub const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_SETTLING_GUEST";

/// The pool the arm builds and destroys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POOL = 'zfsstep16settling';
/// ```
pub const POOL: &str = "zfsstep16settling";

/// The folder holding the pool image and fixture repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXTURE_ROOT = '/var/lib/zfs-step-16-settling-fixture';
/// ```
pub const FIXTURE_ROOT: &str = "/var/lib/zfs-step-16-settling-fixture";

/// The OpenZFS 2.4.4 prefix the guest recipe installs.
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
/// const OPENZFS_PATH = `${OPENZFS_PREFIX}/sbin:${OPENZFS_PREFIX}/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;
/// ```
pub const OPENZFS_PATH: &str = "/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin";

/// The log the build guest script writes inside the shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// log: 'settling-command-build.log'
/// ```
pub const BUILD_LOG: &str = "settling-command-build.log";

/// The log the arm shell guest script writes inside the shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// log: 'settling-command-arm-shell.log'
/// ```
pub const ARM_SHELL_LOG: &str = "settling-command-arm-shell.log";

/// The arm's own test output log inside the shared folder and host logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_LOG = 'settling-command-arm.log';
/// ```
pub const ARM_LOG: &str = "settling-command-arm.log";

/// The host log name for the direct arm-log pull.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// log: 'host-pull-arm.log'
/// ```
pub const HOST_PULL_ARM_LOG: &str = "host-pull-arm.log";

/// The word a line begins with when a test binary returned without running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SKIP_WORD = 'SKIPPED';
/// ```
pub const SKIP_WORD: &str = "SKIPPED";

/// The lines a run must find in the guest's arm log,
/// in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXPECTED_MARKERS = ['SETTLING stands=refused', 'SETTLING gone=settled', 'SETTLING checkout=records-only', 'SETTLING done'] as const;
/// ```
pub const EXPECTED_MARKER_TEXTS: [&str; 4] = [
    "SETTLING stands=refused",
    "SETTLING gone=settled",
    "SETTLING checkout=records-only",
    "SETTLING done",
];

/// The markers as owned words for the arm script and log judgment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...EXPECTED_MARKERS];
/// ```
pub fn expected_markers() -> Vec<String> {
    // Copy each constant marker into an owned list.
    // Why: The shared marker and shell helpers take owned words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...EXPECTED_MARKER_TEXTS];
    // ```
    return EXPECTED_MARKER_TEXTS
        .iter()
        .map(|marker| return (*marker).to_owned())
        .collect();
}

/// The script the guest runs to unpack and build the crate's tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const build = ['set -eu', 'test -f /mnt/shared/subject.tar.gz', ...].join('\n');
/// ```
pub fn build_script() -> String {
    // Join the fixed build steps in the driver's order.
    // Why: The guest builds the pushed snapshot at one job with a swap file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ['set -eu', ...].join('\n');
    // ```
    let lines: Vec<String> = vec![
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
            "cargo test --release --lib --no-run --locked --features test-only-switches --jobs 1",
        ),
    ];
    return lines.join("\n");
}

/// The script the guest runs to perform the arm and judge its own log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arm = ['set -eu', ...EXPECTED_MARKERS.map((marker) => `grep --quiet --fixed-strings ${shellQuote(marker)} ...`)].join('\n');
/// ```
pub fn arm_script(guest_hostname: &str) -> String {
    // Build the arm script with the run's guest hostname and markers.
    // Why: The arm exports its identity and refuses a log lacking a claim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ['set -eu', ...].join('\n');
    // ```
    let mut lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("export PATH={OPENZFS_PATH}:/root/.cargo/bin:$PATH"),
        format!("export {GUEST_VARIABLE}={guest_hostname}"),
        format!("export CLI_GIT_ZFS_SETTLING_POOL={POOL}"),
        format!("export CLI_GIT_ZFS_SETTLING_PREFIX={OPENZFS_PREFIX}"),
        format!("export CLI_GIT_ZFS_SETTLING_ROOT={FIXTURE_ROOT}"),
        format!("cd {CRATE_DIR}/package/git-policy/cli"),
        String::from(
            "if cargo nextest run --release --locked --features test-only-switches --lib --run-ignored all --no-capture --status-level fail --filterset \"test(the_settling_command_guest_arms)\" > /root/settling-command-arm.log 2>&1; then status=0; else status=$?; fi",
        ),
        String::from(
            "cp /root/settling-command-arm.log /mnt/shared/settling-command-arm.log || true",
        ),
        String::from("tail --lines=120 /root/settling-command-arm.log"),
        String::from("test \"$status\" = 0"),
        format!(
            "if grep --quiet '^{SKIP_WORD}' /root/settling-command-arm.log; then echo 'the arm returned without running'; exit 1; fi"
        ),
    ];
    for marker in expected_markers() {
        lines.push(format!(
            "grep --quiet --fixed-strings {} /root/settling-command-arm.log",
            shell_quote(marker.as_str())
        ));
    }
    lines.push(String::from(
        "cp /root/settling-command-arm.log /mnt/shared/settling-command-arm.log",
    ));
    lines.push(format!("zpool destroy -f {POOL} 2>/dev/null || true"));
    lines.push(format!(
        "rm --force {FIXTURE_ROOT}/pool.img 2>/dev/null || true"
    ));
    return lines.join("\n");
}
