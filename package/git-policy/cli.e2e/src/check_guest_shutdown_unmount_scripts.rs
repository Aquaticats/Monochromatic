//! What:
//!  The two shell scripts and shared names of the shutdown-unmount guest arm,
//!  ported from `package/git-policy/cli/e2e/shutdown-unmount-guest-scripts.ts`.
//! Why:
//!  The guest build and the arm run as script text a person reads,
//!  and the driver's own error checks use the same marker list and log names.
//!  Keeping the text in one module lets the captured script corpus hold it byte for byte.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const CRATE_DIR = '/opt/shutdown-unmount-pass';
//! export function buildScript(): string
//! export function armScript({ name }: { name: string }): string
//! ```

/// Import the shared swap size bound.
/// What:
///     `SWAP_GIBIBYTES` is the shell word `6G` the guest swap step uses,
///     carried by the shared guest bounds module.
/// Why:
///     The build script must use the same bound as every other guest driver
///     rather than repeating the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SWAP_GIBIBYTES } from '../bin/mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::SWAP_GIBIBYTES;

/// What:
///  Where the crate is unpacked inside the guest,
///  which every account may traverse.
/// Why:
///  The build script replaces this folder on a reused guest,
///  and the arm script changes into the wrapper package under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CRATE_DIR = '/opt/shutdown-unmount-pass';
/// ```
pub const CRATE_DIR: &str = "/opt/shutdown-unmount-pass";

/// What:
///  Where the guest's cargo keeps its build output outside the replaced crate folder.
/// Why:
///  A second run on a kept guest then pays only for what changed,
///  and the first run's dependencies stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CARGO_TARGET_DIR = '/opt/shutdown-unmount-target';
/// ```
pub const CARGO_TARGET_DIR: &str = "/opt/shutdown-unmount-target";

/// What:
///  The log name the guest's crate build writes inside the shared folder.
/// Why:
///  The driver starts and awaits the build with this one name,
///  and the arm then checks the same build output path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const BUILD_LOG = 'shutdown-unmount-build.log';
/// ```
pub const BUILD_LOG: &str = "shutdown-unmount-build.log";

/// What:
///  The log name the arm's own test output is kept in inside the shared folder.
/// Why:
///  The shell script copies the failed or passing run there,
///  and the driver pulls and judges that one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const ARM_LOG = 'shutdown-unmount-arm.log';
/// ```
pub const ARM_LOG: &str = "shutdown-unmount-arm.log";

/// What:
///  The word a test binary prints at the start of a line when it returned without running its arm.
/// Why:
///  A returning arm is not a passing arm,
///  and the driver rejects any pulled arm log with such a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SKIP_WORD = 'SKIPPED';
/// ```
pub const SKIP_WORD: &str = "SKIPPED";

/// What:
///  The variable the arm reads so it never runs on a machine that is not its guest.
/// Why:
///  The test binary skips itself when this variable is absent,
///  and the driver puts the guest's name into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const GUEST_VARIABLE = 'CLI_GIT_ZFS_SHUTDOWN_UNMOUNT_GUEST';
/// ```
pub const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_SHUTDOWN_UNMOUNT_GUEST";

/// What:
///  The variable naming the pool the sweep arms already read.
/// Why:
///  The arm's own layout uses the same pool variable as the other ZFS sweep arms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POOL_VARIABLE = 'CLI_GIT_ZFS_SWEEP_POOL';
/// ```
const POOL_VARIABLE: &str = "CLI_GIT_ZFS_SWEEP_POOL";

/// What:
///  The variable naming the OpenZFS userspace prefix the sweep arms read.
/// Why:
///  The arm's commands find the installed OpenZFS programs through this variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SBIN_VARIABLE = 'CLI_GIT_ZFS_SWEEP_SBIN';
/// ```
const SBIN_VARIABLE: &str = "CLI_GIT_ZFS_SWEEP_SBIN";

/// What:
///  The variable naming the checkout the arm builds its layout at.
/// Why:
///  The arm and the sweep arms name one checkout path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECKOUT_VARIABLE = 'CLI_GIT_ZFS_SWEEP_CHECKOUT';
/// ```
const CHECKOUT_VARIABLE: &str = "CLI_GIT_ZFS_SWEEP_CHECKOUT";

/// What:
///  The pool the arm's own clone container and checkout dataset live in.
/// Why:
///  The file-backed pool is named once so the build and arm scripts agree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const POOL = 'zfsshutdownunmount';
/// ```
pub const POOL: &str = "zfsshutdownunmount";

/// What:
///  The OpenZFS 2.4.4 prefix the guest's recipe installs.
/// Why:
///  The zpool and zfs commands live under the versioned prefix
///  rather than the guest's system path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const OPENZFS_PREFIX = '/opt/openzfs-2.4.4';
/// ```
pub const OPENZFS_PREFIX: &str = "/opt/openzfs-2.4.4";

/// What:
///  The checkout folder the arm mounts its dataset at.
/// Why:
///  It is a folder of its own so the pool image beside it
///  is never under a path a dataset is mounted at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CHECKOUT = '/var/lib/shutdown-unmount/checkout';
/// ```
pub const CHECKOUT: &str = "/var/lib/shutdown-unmount/checkout";

/// What:
///  The folder the pool image lies in,
///  beside the checkout and never below it.
/// Why:
///  The pool's file-backed image must not sit under a dataset mount point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const POOL_IMAGE_FOLDER = '/var/lib/shutdown-unmount';
/// ```
pub const POOL_IMAGE_FOLDER: &str = "/var/lib/shutdown-unmount";

/// What:
///  The fixed `PATH` the guest's OpenZFS userspace and toolchain need.
/// Why:
///  The arm script starts with this search path
///  so every guest tool resolves from the installed prefix and standard folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPENZFS_PATH = `${OPENZFS_PREFIX}/sbin:${OPENZFS_PREFIX}/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;
/// ```
const OPENZFS_PATH: &str = "/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin";

/// What:
///  The lines a passing run must find in the arm log,
///  one per claim the arm makes.
/// Why:
///  The driver rejects a pulled arm log that lacks any one of these exact strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const EXPECTED_MARKERS = [
///   'SHUTDOWN-UNMOUNT layout=two-mounts',
///   'SHUTDOWN-UNMOUNT readiness=published',
///   'SHUTDOWN-UNMOUNT idle=unmounted',
///   'SHUTDOWN-UNMOUNT busy=held',
///   'SHUTDOWN-UNMOUNT holder=named',
///   'SHUTDOWN-UNMOUNT readiness=withdrawn',
///   'SHUTDOWN-UNMOUNT intent=unchanged',
///   'SHUTDOWN-UNMOUNT second-pass=proves-nothing',
///   'SHUTDOWN-UNMOUNT done',
/// ] as const;
/// ```
pub const EXPECTED_MARKERS: [&str; 9] = [
    "SHUTDOWN-UNMOUNT layout=two-mounts",
    "SHUTDOWN-UNMOUNT readiness=published",
    "SHUTDOWN-UNMOUNT idle=unmounted",
    "SHUTDOWN-UNMOUNT busy=held",
    "SHUTDOWN-UNMOUNT holder=named",
    "SHUTDOWN-UNMOUNT readiness=withdrawn",
    "SHUTDOWN-UNMOUNT intent=unchanged",
    "SHUTDOWN-UNMOUNT second-pass=proves-nothing",
    "SHUTDOWN-UNMOUNT done",
];

/// What:
///  The `export` lines the arm's script starts with,
///  in the order the arm reads them.
/// Why:
///  Every step names its own guest and its own pool,
///  and the captured script corpus pins these four exact lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function armEnvironmentLines({ name }: { name: string }): readonly string[] {
///   return [
///     `export ${GUEST_VARIABLE}=${name}`,
///     `export ${POOL_VARIABLE}=${POOL}`,
///     `export ${SBIN_VARIABLE}=${OPENZFS_PREFIX}/sbin`,
///     `export ${CHECKOUT_VARIABLE}=${CHECKOUT}`,
///   ];
/// }
/// ```
pub fn arm_environment_lines(name: &str) -> Vec<String> {
    // Build one export line per variable, in the captured order.
    let guest_line: String = format!("export {GUEST_VARIABLE}={name}");
    let pool_line: String = format!("export {POOL_VARIABLE}={POOL}");
    let sbin_line: String = format!("export {SBIN_VARIABLE}={OPENZFS_PREFIX}/sbin");
    let checkout_line: String = format!("export {CHECKOUT_VARIABLE}={CHECKOUT}");
    return vec![guest_line, pool_line, sbin_line, checkout_line];
}

/// What:
///  The script the guest runs to unpack the worktree and build the native test binary.
/// Why:
///  The guest's file-backed pool and swap file make the build fit,
///  and the script text is the captured reference for the guest arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function buildScript(): string {
///   return [
///     'set -eu',
///     'test -f /mnt/shared/subject.tar.gz',
///     'cp /mnt/shared/subject.tar.gz /root/subject.tar.gz',
///     `rm --recursive --force ${CRATE_DIR}`,
///     `mkdir --parents ${CRATE_DIR}`,
///     `tar --extract --gzip --file /root/subject.tar.gz --directory ${CRATE_DIR}`,
///     `mkdir --parents ${POOL_IMAGE_FOLDER}`,
///     `if ! ${OPENZFS_PREFIX}/sbin/zpool list -H -o name ${POOL} > /dev/null 2>&1; then`,
///     `  truncate --size 1G ${POOL_IMAGE_FOLDER}/pool.img`,
///     `  ${OPENZFS_PREFIX}/sbin/zpool create -f -O mountpoint=none ${POOL} ${POOL_IMAGE_FOLDER}/pool.img`,
///     'fi',
///     `cd ${CRATE_DIR}/package/git-policy/cli`,
///     'export PATH=/root/.cargo/bin:$PATH',
///     `export CARGO_TARGET_DIR=${CARGO_TARGET_DIR}`,
///     'df --human-readable / /mnt/shared',
///     'free',
///     `if ! swapon --show | grep --quiet /swapfile; then fallocate --length ${SWAP_GIBIBYTES} /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi`,
///     'free',
///     'cargo build --release --test native_binary --locked --features test-only-switches --jobs 1',
///   ].join('\n');
/// }
/// ```
pub fn build_script() -> String {
    // Build every line exactly as the TypeScript module joins them.
    let lines: Vec<String> = vec![
        String::from("set -eu"),
        String::from("test -f /mnt/shared/subject.tar.gz"),
        String::from("cp /mnt/shared/subject.tar.gz /root/subject.tar.gz"),
        format!("rm --recursive --force {CRATE_DIR}"),
        format!("mkdir --parents {CRATE_DIR}"),
        format!("tar --extract --gzip --file /root/subject.tar.gz --directory {CRATE_DIR}"),
        format!("mkdir --parents {POOL_IMAGE_FOLDER}"),
        format!("if ! {OPENZFS_PREFIX}/sbin/zpool list -H -o name {POOL} > /dev/null 2>&1; then"),
        format!("  truncate --size 1G {POOL_IMAGE_FOLDER}/pool.img"),
        format!(
            "  {OPENZFS_PREFIX}/sbin/zpool create -f -O mountpoint=none {POOL} {POOL_IMAGE_FOLDER}/pool.img"
        ),
        String::from("fi"),
        format!("cd {CRATE_DIR}/package/git-policy/cli"),
        String::from("export PATH=/root/.cargo/bin:$PATH"),
        format!("export CARGO_TARGET_DIR={CARGO_TARGET_DIR}"),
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

/// What:
///  The script the guest runs to perform the shutdown-unmount arm and fail on a skipped arm.
/// Why:
///  The arm's own nextest output is copied to the shared folder before any assertion,
///  so a failed run keeps the log the driver reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function armScript({ name }: { name: string }): string {
///   return [
///     'set -eu',
///     `export PATH=${OPENZFS_PATH}:/root/.cargo/bin:$PATH`,
///     ...armEnvironmentLines({ name }),
///     `cd ${CRATE_DIR}/package/git-policy/cli`,
///     `export CARGO_TARGET_DIR=${CARGO_TARGET_DIR}`,
///     `if cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --status-level fail --filterset "test(the_shutdown_unmount_guest_arm)" > /root/${ARM_LOG} 2>&1; then status=0; else status=$?; fi`,
///     `cp /root/${ARM_LOG} /mnt/shared/${ARM_LOG} || true`,
///     `tail --lines=120 /root/${ARM_LOG}`,
///     'test "$status" = 0',
///     `if grep --quiet '^${SKIP_WORD}' /root/${ARM_LOG}; then echo 'the arm returned without running'; exit 1; fi`,
///   ].join('\n');
/// }
/// ```
pub fn arm_script(name: &str) -> String {
    // Start with the environment lines the guest arm reads first.
    let mut lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("export PATH={OPENZFS_PATH}:/root/.cargo/bin:$PATH"),
    ];
    for environment_line in arm_environment_lines(name) {
        lines.push(environment_line);
    }
    lines.push(format!("cd {CRATE_DIR}/package/git-policy/cli"));
    lines.push(format!("export CARGO_TARGET_DIR={CARGO_TARGET_DIR}"));
    lines.push(format!(
        "if cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --status-level fail --filterset \"test(the_shutdown_unmount_guest_arm)\" > /root/{ARM_LOG} 2>&1; then status=0; else status=$?; fi"
    ));
    lines.push(format!("cp /root/{ARM_LOG} /mnt/shared/{ARM_LOG} || true"));
    lines.push(format!("tail --lines=120 /root/{ARM_LOG}"));
    lines.push(String::from("test \"$status\" = 0"));
    lines.push(format!(
        "if grep --quiet '^{SKIP_WORD}' /root/{ARM_LOG}; then echo 'the arm returned without running'; exit 1; fi"
    ));
    return lines.join("\n");
}
