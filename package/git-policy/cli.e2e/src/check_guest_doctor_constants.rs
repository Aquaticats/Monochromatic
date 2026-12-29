//! Constants,
//! script text and required log lines of the ZFS doctor guest driver.

/// Import the store path the adoption fixture owns.
/// What:
///     `STORE_PATH` is the folder where the wrapper keeps its worktree-clone slot records,
///     the path the route arm's private mount wrapper bind-mounts into the guest's home.
/// Why:
///     `in_doctor_mounts` quotes that path into the wrapper script so the arm's nextest run writes its store where the
///     tests expect it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { storePath } from './adoption-guest-fixture.ts';
/// ```
use crate::check_guest_adoption_fixture::STORE_PATH;
/// Import the shell word quoter.
/// What:
///     `shell_quote` wraps a text in single quotes and turns each inner single quote into `'\''`,
///     so a guest's `sh -c` reads the text as one word.
/// Why:
///     `in_doctor_mounts` quotes both the store path and the whole prepare script before placing them in the `unshare`
///     command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellQuote } from './mvm-guest-script.ts';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::shell_quote;

/// Default guest name when the command line names none.
pub const DEFAULT_GUEST_NAME: &str = "git-policy-doctor-route";
/// Default log folder name below the wrapper package folder.
pub const DEFAULT_LOG_DIRECTORY_NAME: &str = "doctor-route-guest-logs";
/// Lifecycle label used by the whole-run reporter.
pub const LIFECYCLE_LABEL: &str = "ZFS doctor guest";
/// Crate folder inside the guest.
pub const CRATE_DIR: &str = "/opt/git-policy-cli-doctor-route";
/// File-backed pool the route arm uses.
pub const POOL: &str = "zpcachyos";
/// Guest variable read by the route arm.
pub const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_DOCTOR_GUEST";
/// Pool variable read by the route arm.
pub const POOL_VARIABLE: &str = "CLI_GIT_ZFS_DOCTOR_POOL";
/// Removal guest variable.
pub const REMOVAL_GUEST_VARIABLE: &str = "CLI_GIT_ZFS_DOCTOR_REMOVAL_GUEST";
/// Removal pool variable.
pub const REMOVAL_POOL_VARIABLE: &str = "CLI_GIT_ZFS_DOCTOR_REMOVAL_POOL";
/// Removal OpenZFS prefix variable.
pub const REMOVAL_PREFIX_VARIABLE: &str = "CLI_GIT_ZFS_DOCTOR_REMOVAL_PREFIX";
/// Removal fixture root variable.
pub const REMOVAL_ROOT_VARIABLE: &str = "CLI_GIT_ZFS_DOCTOR_REMOVAL_ROOT";
/// Removal pool.
pub const REMOVAL_POOL: &str = "zfsdoctorremoval";
/// OpenZFS prefix.
pub const REMOVAL_PREFIX: &str = "/opt/openzfs-2.4.4";
/// Removal fixture root.
pub const REMOVAL_ROOT: &str = "/var/lib/zfs-doctor-removal-fixture";
/// Clone-facts guest variable.
pub const CLONE_FACTS_GUEST_VARIABLE: &str = "CLI_GIT_ZFS_CLONE_FACTS_GUEST";
/// Clone-facts pool variable.
pub const CLONE_FACTS_POOL_VARIABLE: &str = "CLI_GIT_ZFS_CLONE_FACTS_POOL";
/// Clone-facts prefix variable.
pub const CLONE_FACTS_PREFIX_VARIABLE: &str = "CLI_GIT_ZFS_CLONE_FACTS_PREFIX";
/// Clone-facts root variable.
pub const CLONE_FACTS_ROOT_VARIABLE: &str = "CLI_GIT_ZFS_CLONE_FACTS_ROOT";
/// Clone-facts pool.
pub const CLONE_FACTS_POOL: &str = "zfsclonefacts";
/// Clone-facts fixture root.
pub const CLONE_FACTS_ROOT: &str = "/var/lib/zfs-clone-facts-fixture";
/// Guest build log inside the guest.
pub const BUILD_LOG: &str = "doctor-crate-build.log";
/// Guest arm log inside the guest.
pub const ARM_LOG: &str = "doctor-arm.log";
/// Milliseconds the guest crate build may take.
pub const CRATE_BUILD_TIMEOUT_MS: i64 = 5_400_000;
/// Milliseconds the host waits past the build bound.
pub const BUILD_FINISH_MARGIN_MS: i64 = 120_000;
/// Milliseconds one arm may take.
pub const ARM_TIMEOUT_MS: i64 = 2_700_000;
/// Milliseconds the host waits past the arm bound.
pub const ARM_FINISH_MARGIN_MS: i64 = 120_000;

/// The lines a green arm must print,
/// one per claim.
pub const GREEN_MARKERS: [&str; 32] = [
    "DOCTOR-GUEST group-one-passes",
    "DOCTOR-GUEST group-two-passes",
    "DOCTOR-GUEST group-three-passes",
    "DOCTOR-GUEST unloaded-key-is-a-finding",
    "DOCTOR-GUEST container-canmount-is-a-finding",
    "DOCTOR-GUEST nested-row-is-a-finding",
    "DOCTOR-GUEST misfiled-record-is-a-finding",
    "DOCTOR-GUEST staging-forms-are-removed-and-nothing-else-is",
    "DOCTOR-GUEST rename-grant-is-a-finding",
    "DOCTOR-GUEST readiness-from-another-boot-is-a-finding",
    "DOCTOR-GUEST unread-step-facts-are-unknown",
    "DOCTOR-GUEST snapdir-visible-is-a-finding",
    "DOCTOR-GUEST snapdir-hidden-is-a-finding",
    "DOCTOR-GUEST snapdir-default-is-a-finding",
    "DOCTOR-GUEST snapdir-follows-the-container",
    "DOCTOR-GUEST-REMOVAL healthy-lines-pass",
    "DOCTOR-GUEST-REMOVAL lost-lock-is-a-finding",
    "DOCTOR-GUEST-REMOVAL written-lock-passes-and-the-line-wrote-nothing",
    "DOCTOR-GUEST-REMOVAL foreign-lock-is-a-finding",
    "DOCTOR-GUEST-REMOVAL interrupt-state-is-a-finding",
    "DOCTOR-GUEST-REMOVAL blocked-removal-names-the-holder",
    "DOCTOR-GUEST-REMOVAL lost-snapshot-is-a-finding",
    "DOCTOR-GUEST-REMOVAL origin-mark-is-a-finding",
    "DOCTOR-GUEST-REMOVAL pruned-registration-is-a-finding",
    "DOCTOR-GUEST-REMOVAL retention-names-its-fields",
    "CLONE-FACTS-GUEST mounted-clone-passes",
    "CLONE-FACTS-GUEST unmounted-clone-passes",
    "CLONE-FACTS-GUEST staged-clone-is-a-staging-finding",
    "CLONE-FACTS-GUEST stopped-removal-stands-with-its-plan",
    "CLONE-FACTS-GUEST marked-origin-is-a-finding",
    "CLONE-FACTS-GUEST held-clone-names-its-namespace-and-task",
    "CLONE-FACTS-GUEST gather-writes-nothing",
];

/// The swap line both guest scripts carry.
fn swap_step() -> String {
    return String::from(
        "if ! swapon --show | grep --quiet /swapfile; then fallocate --length 6G /swapfile && chmod 600 /swapfile && mkswap --quiet /swapfile && swapon /swapfile; fi",
    );
}

/// The private mount wrapper the route arm puts before its first nextest command.
pub fn in_doctor_mounts() -> String {
    let store: String = shell_quote(STORE_PATH);
    let prepare: String = [
        String::from("set -eu"),
        String::from("test \"$(cat /proc/sys/kernel/hostname)\" = \"$CLI_GIT_ZFS_DOCTOR_GUEST\""),
        String::from("export CARGO_HOME=\"${CARGO_HOME:-$HOME/.cargo}\" RUSTUP_HOME=\"${RUSTUP_HOME:-$HOME/.rustup}\""),
        String::from("export HOME=/var/lib/zfs-doctor-account"),
        format!("mkdir --parents \"$HOME\" {store}"),
        String::from("mount --types tmpfs --options mode=0700 tmpfs \"$HOME\""),
        String::from("install --directory --mode=0755 \"$HOME/store\""),
        format!("mount --bind \"$HOME/store\" {store}"),
        String::from("exec \"$@\""),
    ]
    .join("\n");
    return format!(
        "unshare --mount --propagation private -- sh -c {} doctor-test",
        shell_quote(prepare.as_str())
    );
}

/// The detached guest script that unpacks and builds the crate's test binaries.
pub fn build_script() -> String {
    let lines = [
        String::from("set -eu"),
        swap_step(),
        String::from(
            "if test -f /mnt/shared/subject.tar.gz; then cp /mnt/shared/subject.tar.gz /root/subject.tar.gz; fi",
        ),
        format!("rm --recursive --force {CRATE_DIR}"),
        format!("mkdir --parents {CRATE_DIR}"),
        format!("tar --extract --gzip --file /root/subject.tar.gz --directory {CRATE_DIR}"),
        format!("cd {CRATE_DIR}/package/git-policy/cli"),
        String::from("export PATH=/root/.cargo/bin:$PATH"),
        String::from(
            "cargo build --release --locked --features test-only-switches --bins > /root/doctor-route-build.log 2>&1",
        ),
        String::from(
            "cargo build --release --locked --features test-only-switches --test native_binary >> /root/doctor-route-build.log 2>&1",
        ),
        String::from(
            "cargo test --locked --features test-only-switches --lib --no-run >> /root/doctor-route-build.log 2>&1",
        ),
        String::from("tail --lines=3 /root/doctor-route-build.log"),
    ];
    return lines.join("\n");
}

/// The detached guest script that runs all three doctor arms.
pub fn arm_script(guest_hostname: &str) -> String {
    let mounts: String = in_doctor_mounts();
    let lines = [
        String::from("set -eu"),
        swap_step(),
        format!("cd {CRATE_DIR}/package/git-policy/cli"),
        String::from(
            "export PATH=/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:/root/.cargo/bin:$PATH",
        ),
        String::from("export LD_LIBRARY_PATH=/opt/openzfs-2.4.4/lib"),
        String::from("export HOME=/root"),
        format!("export {GUEST_VARIABLE}={guest_hostname}"),
        format!("export {POOL_VARIABLE}={POOL}"),
        format!("export {REMOVAL_GUEST_VARIABLE}={guest_hostname}"),
        format!("export {REMOVAL_POOL_VARIABLE}={REMOVAL_POOL}"),
        format!("export {REMOVAL_PREFIX_VARIABLE}={REMOVAL_PREFIX}"),
        format!("export {REMOVAL_ROOT_VARIABLE}={REMOVAL_ROOT}"),
        format!("export {CLONE_FACTS_GUEST_VARIABLE}={guest_hostname}"),
        format!("export {CLONE_FACTS_POOL_VARIABLE}={CLONE_FACTS_POOL}"),
        format!("export {CLONE_FACTS_PREFIX_VARIABLE}={REMOVAL_PREFIX}"),
        format!("export {CLONE_FACTS_ROOT_VARIABLE}={CLONE_FACTS_ROOT}"),
        format!(
            "if {mounts} /root/.cargo/bin/cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --status-level pass --filterset \"test(zfs_doctor_route_guest)\" > /root/doctor-route-arm.log 2>&1; then status=0; else status=$?; fi"
        ),
        String::from("cat /root/doctor-route-arm.log"),
        String::from(
            "if /root/.cargo/bin/cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --status-level pass --filterset \"test(zfs_doctor_removal_lines_guest)\" > /root/doctor-removal-arm.log 2>&1; then removal=0; else removal=$?; fi",
        ),
        String::from("cat /root/doctor-removal-arm.log"),
        String::from(
            "if /root/.cargo/bin/cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --status-level pass --filterset \"test(zfs_doctor_clone_facts_guest)\" > /root/doctor-clone-facts-arm.log 2>&1; then clonefacts=0; else clonefacts=$?; fi",
        ),
        String::from("cat /root/doctor-clone-facts-arm.log"),
        String::from("if test $status -ne 0; then exit $status; fi"),
        String::from("if test $removal -ne 0; then exit $removal; fi"),
        String::from("exit $clonefacts"),
    ];
    return lines.join("\n");
}

/// The required marker lines as owned strings for the shared log checker.
pub fn green_markers_owned() -> Vec<String> {
    return GREEN_MARKERS
        .iter()
        .map(|marker| return (*marker).to_owned())
        .collect();
}
