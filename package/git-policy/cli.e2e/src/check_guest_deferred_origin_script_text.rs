//! What:
//!  The guest scripts and required arm markers of the deferred-origin guest check.
//! Why:
//!  The build script puts the wrapper snapshot in the guest and compiles its
//!  library tests;
//!  the arm script runs the ignored deferred-origin test and
//!  proves each planned line from its log.
//!  Both scripts are fixed text so the
//!  Rust driver changes no word the guest expects.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const build = ['set -eu', ...].join('\n');
//! const arm = [..., ...EXPECTED_MARKERS.map(m => `grep --quiet --fixed-strings ${shellQuote(m)} /root/deferred-origin-arm.log`)].join('\n');
//! ```

/// Import the shared swap file size word.
/// What:
///     `SWAP_GIBIBYTES` is the `6G` size every guest check gives its swap file.
/// Why:
///     Compiling the wrapper's library tests needs more memory than an 8 GiB
///     guest has left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SWAP_GIBIBYTES } from './mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::SWAP_GIBIBYTES;

/// Import the shared shell quotation so guest scripts quote marker lines
/// exactly as every guest script does.
/// What:
///     `shell_quote` is the ported `shellQuote` from
///     `bin/mvm-guest-command-line.ts` (sibling helpers build guest command
///     lines and detached scripts).
/// Why:
///     A marker line with a space must reach the guest shell as one word.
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
/// const CRATE_DIR = '/opt/deferred-origin-check';
/// ```
pub const CRATE_DIR: &str = "/opt/deferred-origin-check";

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

/// The environment the arm reads so it never opens the host's device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GUEST_VARIABLE = 'CLI_GIT_ZFS_DEFERRED_ORIGIN_GUEST';
/// ```
pub const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_DEFERRED_ORIGIN_GUEST";

/// The pool the arm builds and destroys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POOL = 'zfsstep15';
/// ```
pub const POOL: &str = "zfsstep15";

/// The folder the pool's image and the fixtures live under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXTURE_ROOT = '/var/lib/zfs-step-15-fixture';
/// ```
pub const FIXTURE_ROOT: &str = "/var/lib/zfs-step-15-fixture";

/// The OpenZFS prefix the guest's recipe installs.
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
pub const OPENZFS_PATH: &str = concat!(
    "/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:",
    "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
);

/// The lines a run must find in the guest's arm log,
/// one per arm it performed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXPECTED_MARKERS = [
///   'DEFERRED planned=proceed mark=0',
///   'DEFERRED marked counts clones=1 holds=Counted(0)',
///   'DEFERRED marked=refused step=origin-mark',
///   'DEFERRED reaped=gone origin=',
///   'DEFERRED promoted=refused',
///   'DEFERRED done',
/// ] as const;
/// ```
pub const EXPECTED_MARKERS: [&str; 6] = [
    "DEFERRED planned=proceed mark=0",
    "DEFERRED marked counts clones=1 holds=Counted(0)",
    "DEFERRED marked=refused step=origin-mark",
    "DEFERRED reaped=gone origin=",
    "DEFERRED promoted=refused",
    "DEFERRED done",
];

/// The guest script that unpacks the snapshot and builds the crate's library tests.
///
/// It runs with one build job because one harness the arm starts takes the
/// guest's whole memory on its own,
/// as the TypeScript comment records.
/// The swap file gives that one compiler room on an 8 GiB guest,
/// as in the other guest checks.
/// A failed build prints the end of its log,
/// because the guest that holds the log is deleted afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const build = [
///   'set -eu',
///   'if test -f /root/subject.tar.gz; then :; else cp /mnt/shared/subject.tar.gz /root/subject.tar.gz; fi',
///   `rm --recursive --force ${CRATE_DIR}`,
///   `mkdir --parents ${CRATE_DIR}`,
///   `tar --extract --gzip --file /root/subject.tar.gz --directory ${CRATE_DIR}`,
///   `cd ${CRATE_DIR}/package/git-policy/cli`,
///   'export PATH=/root/.cargo/bin:$PATH',
///   `if ! swapon --show | grep --quiet /swapfile; then fallocate --length ${SWAP_GIBIBYTES} /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi`,
///   'if cargo test --release --lib --no-run --locked --features test-only-switches -j 1 > /root/deferred-origin-build.log 2>&1; then status=0; else status=$?; fi',
///   'tail --lines=40 /root/deferred-origin-build.log',
///   'exit "$status"',
/// ].join('\n');
/// ```
pub fn build_script() -> String {
    // What: `vec![...]` owns each fixed line of the build script in order.
    // Why:  The lines are joined into the single script `mvm exec` receives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = ['set -eu', ...];
    // ```
    let lines: Vec<String> = vec![
        String::from("set -eu"),
        String::from(
            "if test -f /root/subject.tar.gz; then :; else cp /mnt/shared/subject.tar.gz /root/subject.tar.gz; fi",
        ),
        format!("rm --recursive --force {CRATE_DIR}"),
        format!("mkdir --parents {CRATE_DIR}"),
        format!("tar --extract --gzip --file /root/subject.tar.gz --directory {CRATE_DIR}"),
        format!("cd {CRATE_DIR}/package/git-policy/cli"),
        String::from("export PATH=/root/.cargo/bin:$PATH"),
        format!(
            "if ! swapon --show | grep --quiet /swapfile; then fallocate --length {SWAP_GIBIBYTES} /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi"
        ),
        String::from(
            "if cargo test --release --lib --no-run --locked --features test-only-switches -j 1 > /root/deferred-origin-build.log 2>&1; then status=0; else status=$?; fi",
        ),
        String::from("tail --lines=40 /root/deferred-origin-build.log"),
        String::from("exit \"$status\""),
    ];
    // What: `.join("\n")` puts one newline between adjacent lines and none at
    // the end, matching `Array.join` in TypeScript.
    // Why:  The guest's `sh -ec` sees the exact script text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines.join('\n');
    // ```
    return lines.join("\n");
}

/// The guest script that runs the deferred-origin arm,
/// proves its markers and
/// copies its log to the shared folder.
///
/// `hostname` is the guest's expected hostname,
/// which the virtual provider
/// reads from its record when the backend is `local-beam-gcloud`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arm = [
///   'set -eu',
///   `export PATH=${OPENZFS_PATH}:/root/.cargo/bin:$PATH`,
///   `export ${GUEST_VARIABLE}=${backend.hostnameOf(chosen.name)}`,
///   `export CLI_GIT_ZFS_DEFERRED_ORIGIN_POOL=${POOL}`,
///   `export CLI_GIT_ZFS_DEFERRED_ORIGIN_PREFIX=${OPENZFS_PREFIX}`,
///   `export CLI_GIT_ZFS_DEFERRED_ORIGIN_ROOT=${FIXTURE_ROOT}`,
///   `cd ${CRATE_DIR}/package/git-policy/cli`,
///   'if cargo nextest ... > /root/deferred-origin-arm.log 2>&1; then status=0; else status=$?; fi',
///   'tail --lines=40 /root/deferred-origin-arm.log',
///   'test "$status" = 0',
///   `if grep --quiet '^SKIPPED' /root/deferred-origin-arm.log; then echo 'the arm returned without running'; exit 1; fi`,
///   ...EXPECTED_MARKERS.map(m => `grep --quiet --fixed-strings ${shellQuote(m)} /root/deferred-origin-arm.log`),
///   'cp /root/deferred-origin-arm.log /mnt/shared/deferred-origin-arm.log',
///   `zpool destroy -f ${POOL} 2>/dev/null || true`,
///   `rm --force ${FIXTURE_ROOT}/pool.img 2>/dev/null || true`,
/// ].join('\n');
/// ```
pub fn arm_script(hostname: &str) -> String {
    // What: Start with every fixed arm line before the per-marker checks.
    // Why:  The environment exports and test invocation are identical for every
    //       backend except the expected hostname.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = ['set -eu', `export PATH=...`, ...];
    // ```
    let mut lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("export PATH={OPENZFS_PATH}:/root/.cargo/bin:$PATH"),
        format!("export {GUEST_VARIABLE}={hostname}"),
        format!("export CLI_GIT_ZFS_DEFERRED_ORIGIN_POOL={POOL}"),
        format!("export CLI_GIT_ZFS_DEFERRED_ORIGIN_PREFIX={OPENZFS_PREFIX}"),
        format!("export CLI_GIT_ZFS_DEFERRED_ORIGIN_ROOT={FIXTURE_ROOT}"),
        format!("cd {CRATE_DIR}/package/git-policy/cli"),
        String::from(
            "if cargo nextest run --release --locked --features test-only-switches --lib --run-ignored all --no-capture --status-level all --filterset \"test(the_deferred_origin_guest_arms)\" > /root/deferred-origin-arm.log 2>&1; then status=0; else status=$?; fi",
        ),
        String::from("tail --lines=40 /root/deferred-origin-arm.log"),
        String::from("test \"$status\" = 0"),
        String::from(
            "if grep --quiet '^SKIPPED' /root/deferred-origin-arm.log; then echo 'the arm returned without running'; exit 1; fi",
        ),
    ];
    // What: Add one grep line per expected marker in their fixed order.
    // Why:  A returned arm leaves a log without these lines, so the guest fails
    //       before the host sees a green status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const marker of EXPECTED_MARKERS) lines.push(`grep --quiet --fixed-strings ${shellQuote(marker)} /root/deferred-origin-arm.log`);
    // ```
    for marker in EXPECTED_MARKERS {
        // What: Quote the marker as one shell word and build its grep line.
        // Why:  Spaces and punctuation in a marker must not split grep's argument.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(`grep --quiet --fixed-strings ${shellQuote(marker)} /root/deferred-origin-arm.log`);
        // ```
        let quoted: String = shell_quote(marker);
        lines.push(format!(
            "grep --quiet --fixed-strings {quoted} /root/deferred-origin-arm.log"
        ));
    }
    // What: Append the log copy and the cleanup commands that run even when
    // the arm failed.
    // Why:  The host pulls the copied log, and the guest is left ready for
    //       another run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push('cp /root/deferred-origin-arm.log /mnt/shared/deferred-origin-arm.log');
    // lines.push(`zpool destroy -f ${POOL} 2>/dev/null || true`);
    // lines.push(`rm --force ${FIXTURE_ROOT}/pool.img 2>/dev/null || true`);
    // ```
    lines.push(String::from(
        "cp /root/deferred-origin-arm.log /mnt/shared/deferred-origin-arm.log",
    ));
    lines.push(format!("zpool destroy -f {POOL} 2>/dev/null || true"));
    lines.push(format!(
        "rm --force {FIXTURE_ROOT}/pool.img 2>/dev/null || true"
    ));
    // What: Join the lines with single newlines, no trailing newline.
    // Why:  This is the exact script the TypeScript driver hands `mvm`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines.join('\n');
    // ```
    return lines.join("\n");
}
