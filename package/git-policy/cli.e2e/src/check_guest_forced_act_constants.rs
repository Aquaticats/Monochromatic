//! Constants of the forced-act guest driver and its two guest arms.
//!
//! What:
//!  The marker lists,
//!  bounds,
//!  guest paths and libtest build constants the
//!  TypeScript driver and its helper modules declare.
//! Why:
//!  The captured driver cases,
//!  the arm script builder and the libtest builder
//!  share one declaration per value,
//!  so the Rust port cannot drift from them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const EXPECTED_MARKERS = ['FORCEDACT phase=path-holder-asked', ...] as const;
//! ```

/// What:
///  The guest name a line that names none asks for.
/// Why:
///  The driver's default `--name` value is `forced-act`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// defaultName: 'forced-act';
/// ```
pub const DEFAULT_NAME: &str = "forced-act";

/// What:
///  Milliseconds the guest arm may take.
/// Why:
///  Eight phases include the harness's termination wait and the locked
///  holder's stop;
///  TypeScript passes 900_000 ms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_TIMEOUT_MS = 900_000;
/// ```
pub const ARM_TIMEOUT_MS: i64 = 900_000;

/// What:
///  Milliseconds the host waits past a detached script's own bound.
/// Why:
///  The guest's own timeout fires inside the guest first;
///  this margin only
///  covers the guest agent's lateness.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FINISH_MARGIN_MS = 600_000;
/// ```
pub const FINISH_MARGIN_MS: i64 = 600_000;

/// What:
///  The lines a run must find in the guest's arm log,
///  one per phase.
/// Why:
///  The driver greps each marker literally and fails when one is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXPECTED_MARKERS = [
///   'FORCEDACT phase=path-holder-asked',
///   'FORCEDACT phase=path-holder-killed',
///   'FORCEDACT phase=namespace-way8-systemd-shape',
///   'FORCEDACT phase=namespace-way8-peer-sent-to-way7',
///   'FORCEDACT phase=namespace-way7-repaired',
///   'FORCEDACT phase=namespace-way7-shared',
///   'FORCEDACT phase=locked-holder-refused',
///   'FORCEDACT phase=locked-holder-stopped-through-its-unit',
///   'FORCEDACT phase=locked-unit-report-names-the-stop',
///   'FORCEDACT phase=taskless-namespace',
///   'FORCEDACT phase=locked-unit-fallback',
///   'FORCEDACT phase=other-account-task-ended',
///   'FORCEDACT phase=system-unit-task-ended',
///   'FORCEDACT phase=arm-finished',
/// ] as const;
/// ```
pub const EXPECTED_MARKERS: [&str; 14] = [
    "FORCEDACT phase=path-holder-asked",
    "FORCEDACT phase=path-holder-killed",
    "FORCEDACT phase=namespace-way8-systemd-shape",
    "FORCEDACT phase=namespace-way8-peer-sent-to-way7",
    "FORCEDACT phase=namespace-way7-repaired",
    "FORCEDACT phase=namespace-way7-shared",
    "FORCEDACT phase=locked-holder-refused",
    "FORCEDACT phase=locked-holder-stopped-through-its-unit",
    "FORCEDACT phase=locked-unit-report-names-the-stop",
    "FORCEDACT phase=taskless-namespace",
    "FORCEDACT phase=locked-unit-fallback",
    "FORCEDACT phase=other-account-task-ended",
    "FORCEDACT phase=system-unit-task-ended",
    "FORCEDACT phase=arm-finished",
];

/// What:
///  The lines the guest's `release-*` phases must write.
/// Why:
///  Those six phases size the destroy's re-ask bound and run as one test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RELEASE_MARKERS = [
///   'FORCEDACT phase=release-cwd-term',
///   'FORCEDACT phase=release-cwd-kill',
///   'FORCEDACT phase=release-open-file-term',
///   'FORCEDACT phase=release-open-file-kill',
///   'FORCEDACT phase=release-own-namespace-term',
///   'FORCEDACT phase=release-own-namespace-kill',
/// ] as const;
/// ```
pub const RELEASE_MARKERS: [&str; 6] = [
    "FORCEDACT phase=release-cwd-term",
    "FORCEDACT phase=release-cwd-kill",
    "FORCEDACT phase=release-open-file-term",
    "FORCEDACT phase=release-open-file-kill",
    "FORCEDACT phase=release-own-namespace-term",
    "FORCEDACT phase=release-own-namespace-kill",
];

/// What:
///  The arm log name inside the guest's shared folder.
/// Why:
///  It names the removed old log and the detached script's own three files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const log = 'guest-forced-act-shell.log';
/// ```
pub const ARM_SHARED_LOG: &str = "guest-forced-act-shell.log";

/// What:
///  The release arm log name inside the guest's shared folder.
/// Why:
///  The release phases use their own step,
///  launcher and log files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const log = 'guest-forced-act-release-shell.log';
/// ```
pub const RELEASE_SHARED_LOG: &str = "guest-forced-act-release-shell.log";

/// What:
///  The `mvm` image the libtest build runs in.
/// Why:
///  The tag encodes the measured CachyOS zigbuild image of 2026-11-29.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBTEST_IMAGE = 'localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29';
/// ```
pub const LIBTEST_IMAGE: &str = "localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29";

/// What:
///  The Containerfile basename the absent-image refusal names.
/// Why:
///  A run that finds no image is told which file records the command that
///  makes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// basename(LIBTEST_IMAGE_CONTAINERFILE);
/// ```
pub const LIBTEST_IMAGE_CONTAINERFILE_FILE: &str = "forced-act-guest-libtest-image.Containerfile";

/// What:
///  The guest folder the pushed archive is unpacked into.
/// Why:
///  Both arms unpack the libtest archive into one folder under `/root`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBTEST_FOLDER_IN_THE_GUEST = '/root/forced-act-libtest';
/// ```
pub const LIBTEST_FOLDER_IN_THE_GUEST: &str = "/root/forced-act-libtest";

/// What:
///  The guest path of the pushed libtest binary.
/// Why:
///  Both arm scripts start this exact path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBTEST_BINARY_IN_THE_GUEST = '/root/forced-act-libtest/git-policy-cli-libtest';
/// ```
pub const LIBTEST_BINARY_IN_THE_GUEST: &str = "/root/forced-act-libtest/git-policy-cli-libtest";

/// What:
///  The archive's own name.
/// Why:
///  The build,
///  push and guest unpack all spell this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBTEST_ARCHIVE_NAME = 'forced-act-libtest.tar.gz';
/// ```
pub const LIBTEST_ARCHIVE_NAME: &str = "forced-act-libtest.tar.gz";

/// What:
///  The guest path of the pushed archive.
/// Why:
///  Every backend mounts or makes `/mnt/shared`,
///  where the arm reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBTEST_ARCHIVE_IN_THE_GUEST = '/mnt/shared/forced-act-libtest.tar.gz';
/// ```
pub const LIBTEST_ARCHIVE_IN_THE_GUEST: &str = "/mnt/shared/forced-act-libtest.tar.gz";

/// What:
///  Where the container finds the crate.
/// Why:
///  Compile-time paths must equal the paths the arm runs at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTAINER_SOURCE_ROOT = '/opt/forced-act';
/// ```
pub const CONTAINER_SOURCE_ROOT: &str = "/opt/forced-act";

/// What:
///  What every executable path the container reports opens with.
/// Why:
///  The host finds the built file by stripping this prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTAINER_SOURCE_ROOT_PREFIX = `${CONTAINER_SOURCE_ROOT}/`;
/// ```
pub const CONTAINER_SOURCE_ROOT_PREFIX: &str = "/opt/forced-act/";

/// What:
///  The crate's path below the container's source root.
/// Why:
///  The container works in the same repository-relative folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTAINER_CRATE_PATH = 'package/git-policy/cli';
/// ```
pub const CONTAINER_CRATE_PATH: &str = "package/git-policy/cli";

/// What:
///  The triple `cargo zigbuild` is given for the guest's glibc floor.
/// Why:
///  Ubuntu 24.04 answers `GLIBC_2.39`,
///  so the binary must link against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBTEST_TARGET = 'x86_64-unknown-linux-gnu.2.39';
/// ```
pub const LIBTEST_TARGET: &str = "x86_64-unknown-linux-gnu.2.39";

/// What:
///  The container's measured memory bound.
/// Why:
///  The round of 2026-11-29 ran its build under ten gigabytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBTEST_CONTAINER_LIMITS = { memory: '10g', cpus: 4, pidsLimit: 4_096 };
/// ```
pub const LIBTEST_CONTAINER_MEMORY: &str = "10g";

/// What:
///  The container's measured CPU bound.
/// Why:
///  The measured build took four CPUs whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// cpus: 4;
/// ```
pub const LIBTEST_CONTAINER_CPUS: f64 = 4.0;

/// What:
///  The container's process bound.
/// Why:
///  Every container of this package keeps the measured process cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pidsLimit: 4_096;
/// ```
pub const LIBTEST_CONTAINER_PIDS_LIMIT: u64 = 4_096;

/// What:
///  Milliseconds the container's build may take.
/// Why:
///  Four times the longest measured build of 458 s,
///  so a hang stops and an
///  honest build has room.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBTEST_BUILD_TIMEOUT_MS = 1_800_000;
/// ```
pub const LIBTEST_BUILD_TIMEOUT_MS: i64 = 1_800_000;

/// What:
///  The container build log name.
/// Why:
///  The log holds the artifact line and the appended build facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_LOG = 'host-libtest-build.log';
/// ```
pub const LIBTEST_BUILD_LOG: &str = "host-libtest-build.log";

/// What:
///  The measurement root inside the guest.
/// Why:
///  The measurement step creates its slot and destination under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASUREMENT_ROOT = '/var/lib/zfs-forced-act-fixture';
/// ```
pub const MEASUREMENT_ROOT: &str = "/var/lib/zfs-forced-act-fixture";

/// What:
///  Milliseconds the measurement step may take.
/// Why:
///  The step starts a user manager and two transient units around four reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASUREMENT_TIMEOUT_MS = 600_000;
/// ```
pub const MEASUREMENT_TIMEOUT_MS: i64 = 600_000;

/// What:
///  The lines the measurement step must print.
/// Why:
///  Each marker states one fact the step measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASUREMENT_MARKERS = [
///   'MEASURE phase=documentation',
///   'MEASURE phase=linger',
///   'MEASURE phase=slot',
///   'MEASURE variant=private-mounts',
///   'MEASURE variant=private-users',
///   'MEASURE phase=finished',
/// ] as const;
/// ```
pub const MEASUREMENT_MARKERS: [&str; 6] = [
    "MEASURE phase=documentation",
    "MEASURE phase=linger",
    "MEASURE phase=slot",
    "MEASURE variant=private-mounts",
    "MEASURE variant=private-users",
    "MEASURE phase=finished",
];

/// What:
///  Milliseconds the stops report step may take.
/// Why:
///  One crate test's build and one phase of kernel work on a rented machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STOPS_REPORT_TIMEOUT_MS = 2_400_000;
/// ```
pub const STOPS_REPORT_TIMEOUT_MS: i64 = 2_400_000;

/// What:
///  The lines the stops report phase must print.
/// Why:
///  The step refuses a log that lacks one of these facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STOPS_REPORT_MARKERS = [
///   'FORCEDACT phase=locked-unit-report-names-the-stop',
///   'journal-unit-field=found',
///   'unmount-after=accepted',
///   'destroy-after=gone',
/// ] as const;
/// ```
pub const STOPS_REPORT_MARKERS: [&str; 4] = [
    "FORCEDACT phase=locked-unit-report-names-the-stop",
    "journal-unit-field=found",
    "unmount-after=accepted",
    "destroy-after=gone",
];
