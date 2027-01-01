//! What:
//!  The native-binary test arms,
//!  the built-removal shell arm and the shutdown arm's scripts.
//! Why:
//!  These arms run nextest or the installed wrapper in the guest,
//!  and the captured calls pin their environments and filtersets.

/// Import the export lines every arm of this driver starts with.
/// What:
///     `arm_environment(hostname)` answers the lines that set `set -eu`,
///     change into `CRATE_PACKAGE`,
///     add the guest's cargo bin and OpenZFS tools to `PATH`,
///     set `LD_LIBRARY_PATH` and export `CLI_GIT_ZFS_STEP19_GUEST` with the hostname.
/// Why:
///     Each script here starts with those lines so a stray run refuses and the guest's own cargo and zfs tools are found,
///     and that shared text comes from the build-scripts module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { armEnvironment } from './build.ts';
/// ```
use crate::check_guest_checkout_boot_build_scripts::arm_environment;
/// Import the guest fixture paths the arm scripts below spell.
/// What:
///     `CHECKOUT_DATASET` and `CHECKOUT_PATH` are the encrypted checkout dataset and where it mounts;
///     `CONTAINER_DATASET` is the unmounted clone container;
///     `CRATE_PACKAGE` is the package folder inside the guest's build;
///     `INSTALLED_PROGRAM` is the root-owned handler path every unit names;
///     `OPEN_ZFS_PATH`,
///     `OPEN_ZFS_SBIN` and `OPEN_ZFS_LIBRARY` are the guest's OpenZFS tool and library folders;
///     `POOL` is the guest's ZFS pool;
///     `RELEASE_BINARY` is the built release binary inside the guest.
/// Why:
///     The enclosed-unit,
///     refused-removal,
///     built-removal and shutdown scripts all name these same guest paths,
///     so they take the shared constants rather than typing the folders again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkoutDataset, checkoutPath, containerDataset, cratePackage, installedProgram, openZfsLibrary, openZfsPath, openZfsSbin, pool, releaseBinary } from './fixture.ts';
/// ```
use crate::check_guest_checkout_boot_constants::{
    CHECKOUT_DATASET,
    CHECKOUT_PATH,
    CONTAINER_DATASET,
    CRATE_PACKAGE,
    INSTALLED_PROGRAM,
    OPEN_ZFS_LIBRARY,
    OPEN_ZFS_PATH,
    OPEN_ZFS_SBIN,
    POOL,
    RELEASE_BINARY,
};
/// Import the shell words that set a guest build's jobs and codegen units.
/// What:
///     `guest_build_words()` computes the job count and codegen units from the guest's own processors and memory;
///     its sibling fixed `CARGO_BUILD_JOBS=1` kept a large guest on one processor.
/// Why:
///     the nextest runs below prefix those words to their cargo command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestBuildWords } from './guest-build-shell-words.ts';
/// ```
use crate::guest_build_shell_words::guest_build_words;

/// The enclosed unit arm's test name.
pub const ENCLOSED_UNIT_TEST: &str = "zfs_enclosed_unit_guest::zfs_enclosed_unit_guest";

/// The enclosed unit arm's marker line.
pub const ENCLOSED_UNIT_MARKER: &str = "ENCLOSED-UNIT arm=idle-copy worktree=gone clone=gone";

/// The two refused-removal tests.
pub const REFUSED_REMOVAL_TESTS: [&str; 2] = [
    "zfs_refused_removal_guest::zfs_refused_removal_guest_the_ended_command_leaves_the_worktree_mounted",
    "zfs_refused_removal_guest::zfs_refused_removal_guest_the_killed_command_leaves_the_worktree_mounted",
];

/// The refused-removal arm's marker lines.
pub const REFUSED_REMOVAL_MARKERS: &[&str] = &[
    "REFUSED-REMOVAL arm=ended request=withdrawn worktree=mounted file=kept",
    "REFUSED-REMOVAL arm=ended done",
    "REFUSED-REMOVAL arm=killed request=refused worktree=mounted file=kept cancel=reversed",
    "REFUSED-REMOVAL arm=killed done",
];

/// The built-removal arm's marker.
pub const BUILT_REMOVAL_MARKER: &str =
    "BUILT-REMOVAL root-copy=answered unmount=reached clone=gone slot=unmounted";

/// The stop-line guest test name.
pub const STOP_TEST: &str = "zfs_shutdown_stop_line_guest::the_shutdown_stop_line_guest_arm";

/// The holder unit the shutdown arm plants.
pub const HOLDER_UNIT: &str = "step19-stop-holder.service";

/// The shutdown scene markers.
pub const STOP_SCENE_MARKERS: &[&str] = &[
    "STEP19-STOP scene=start",
    "STEP19-STOP clone slot=one",
    "STEP19-STOP clone slot=two",
    "STEP19-STOP mounted slot=one",
    "STEP19-STOP mounted slot=two",
    "STEP19-STOP holder=started",
    "STEP19-STOP readiness=published",
    "STEP19-STOP journal=kept",
    "STEP19-STOP scene=ready",
];

/// The shutdown reading markers.
pub const STOP_READING_MARKERS: &[&str] = &[
    "STEP19-STOP read=start",
    "STEP19-STOP stop-line=",
    "STEP19-STOP readiness=withdrawn-by-the-stop",
    "STEP19-STOP idle=unmounted",
    "STEP19-STOP busy=held",
    "STEP19-STOP counts=2-1-1-0",
    "STEP19-STOP intent=unchanged",
    "STEP19-STOP holder=named",
    "STEP19-STOP holder=ended",
    "STEP19-STOP read=done",
];

/// The account-owned claim control's test name.
pub const CLAIM_OWNER_TEST: &str = "removing_a_worktree_clone_and_settling_what_it_leaves::running_the_root_handler_and_the_sweep_it_begins::sweep_one_clone::tests::an_account_owned_claim_is_answered_by_a_handler_of_another_user";

/// The guest script that runs the enclosed-unit test.
pub fn enclosed_unit_script(hostname: &str) -> String {
    let log: &str = "guest-step19-enclosed-unit.log";
    let mut lines: Vec<String> = arm_environment(hostname);
    lines.extend([
        format!("export CLI_GIT_ZFS_SWEEP_SBIN={OPEN_ZFS_SBIN}"),
        format!("export CLI_GIT_ZFS_REMOVAL_FORCE_GUEST={hostname}"),
        format!("export CLI_GIT_ZFS_ENCLOSED_UNIT_GUEST={hostname}"),
        format!("export PATH=/root/.cargo/bin:{OPEN_ZFS_PATH}"),
        format!("export LD_LIBRARY_PATH={OPEN_ZFS_LIBRARY}"),
        format!("cd {CRATE_PACKAGE}"),
        format!(
            "if {} cargo nextest run --release --locked --test native_binary --features test-only-switches --no-capture --no-fail-fast --status-level pass --filterset 'test({ENCLOSED_UNIT_TEST})' > /root/{log} 2>&1; then status=0; else status=$?; fi",
            guest_build_words()
        ),
        format!("tail --lines=200 /root/{log}"),
        String::from("test \"$status\" = 0"),
    ]);
    return lines.join("\n");
}

/// The guest script that runs both refused-removal tests.
pub fn refused_removal_script(hostname: &str) -> String {
    let log: &str = "guest-step19-refused-removal.log";
    let mut lines: Vec<String> = arm_environment(hostname);
    lines.extend([
        format!("export CLI_GIT_ZFS_SWEEP_SBIN={OPEN_ZFS_SBIN}"),
        format!("export CLI_GIT_ZFS_REMOVAL_FORCE_GUEST={hostname}"),
        format!("export PATH=/root/.cargo/bin:{OPEN_ZFS_PATH}"),
        format!("export LD_LIBRARY_PATH={OPEN_ZFS_LIBRARY}"),
        format!("cd {CRATE_PACKAGE}"),
        format!(
            "if {} cargo nextest run --release --locked --test native_binary --features test-only-switches --no-capture --no-fail-fast --status-level pass --filterset 'test(zfs_refused_removal_guest_the_ended_command_leaves_the_worktree_mounted) | test(zfs_refused_removal_guest_the_killed_command_leaves_the_worktree_mounted)' > /root/{log} 2>&1; then status=0; else status=$?; fi",
            guest_build_words()
        ),
        format!("tail --lines=200 /root/{log}"),
        String::from("test \"$status\" = 0"),
    ]);
    return lines.join("\n");
}

/// The guest script that makes one removal through the installed handler.
pub fn built_removal_script() -> String {
    return [
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH}"),
        format!("export LD_LIBRARY_PATH={OPEN_ZFS_LIBRARY}"),
        format!("if test \"$(zfs get -H -o value keystatus {CHECKOUT_DATASET})\" = unavailable; then zfs load-key {CHECKOUT_DATASET}; fi"),
        format!("if ! findmnt --target {CHECKOUT_PATH} --noheadings --output SOURCE | grep --quiet --fixed-strings \"{CHECKOUT_DATASET}\"; then zfs mount {CHECKOUT_DATASET}; fi"),
        format!("mount --make-rshared {CHECKOUT_PATH}"),
        String::from("install --directory --mode=0755 /etc/zfs/zed.d"),
        String::from("install --directory --mode=0755 /opt/openzfs-2.4.4/etc/zfs/zed.d"),
        format!("ln --symbolic --force {INSTALLED_PROGRAM} /etc/zfs/zed.d/history_event-mount_git_worktree_clone_datasets"),
        format!("ln --symbolic --force {INSTALLED_PROGRAM} /opt/openzfs-2.4.4/etc/zfs/zed.d/history_event-mount_git_worktree_clone_datasets"),
        String::from("systemctl enable zfs-zed.service"),
        String::from("systemctl restart zfs-zed.service"),
        format!("{INSTALLED_PROGRAM} monochromatic-git-policy-cli zfs-root start-probe > /root/built-removal/start-probe.log 2>&1"),
        format!("{INSTALLED_PROGRAM} monochromatic-git-policy-cli zfs-root boot-reconcile > /root/built-removal/boot-reconcile.log 2>&1"),
        String::from("mkdir --parents /root/built-removal/bin /root/built-removal/runtime"),
        String::from("chmod 0700 /root/built-removal/runtime"),
        format!("ln --symbolic --force {RELEASE_BINARY} /root/built-removal/bin/git"),
        String::from("export HOME=/root"),
        String::from("export XDG_RUNTIME_DIR=/root/built-removal/runtime"),
        String::from("export GIT_CONFIG_NOSYSTEM=1"),
        String::from("export GIT_CONFIG_GLOBAL=/nonexistent-global-config"),
        format!("if ! /usr/bin/git -C {CHECKOUT_PATH} ls-files --error-unmatch .gitignore >/dev/null 2>&1; then printf '/.claude/\\n' > {CHECKOUT_PATH}/.gitignore; /usr/bin/git -C {CHECKOUT_PATH} add .gitignore; /usr/bin/git -C {CHECKOUT_PATH} -c user.name=step19 -c user.email=step19@example.invalid commit --quiet --message 'the built removal arm base'; fi"),
        String::from("export PATH=/root/built-removal/bin:$PATH"),
        format!("if ! zfs list -H -o name {POOL}/user-cache >/dev/null 2>&1; then zfs create -o mountpoint=/root/.cache {POOL}/user-cache; fi"),
        String::from("mount --make-shared /root/.cache 2>/dev/null || true"),
        String::from("inode=$(stat --format=%i /root/.cache)"),
        String::from("device=$(stat --format=%d /root/.cache)"),
        format!("printf '{{\"version\":\"v1\",\"kind\":\"user-cache-pin\",\"source\":\"{POOL}/user-cache\",\"root-inode\":\"%s\",\"device\":\"%s\"}}\\n' \"$inode\" \"$device\" > /var/lib/monochromatic-git-policy-cli/user-cache-pin"),
        String::from("chmod 0644 /var/lib/monochromatic-git-policy-cli/user-cache-pin"),
        format!("git -C {CHECKOUT_PATH} worktree add --quiet --detach .claude/worktrees/built-removal"),
        format!("findmnt --target {CHECKOUT_PATH}/.claude/worktrees/built-removal --noheadings --output SOURCE | grep --quiet 'built-removal'"),
        format!("git -C {CHECKOUT_PATH} worktree remove {CHECKOUT_PATH}/.claude/worktrees/built-removal > /root/built-removal/remove.log 2>&1 || {{ cat /root/built-removal/remove.log; exit 1; }}"),
        format!("if zfs list -H -o name {POOL}/ROOT/home/monochromatic-git-worktree-clone-datasets/built-removal >/dev/null 2>&1; then cat /root/built-removal/remove.log; exit 1; fi"),
        format!("if findmnt --target {CHECKOUT_PATH}/.claude/worktrees/built-removal >/dev/null 2>&1; then cat /root/built-removal/remove.log; exit 1; fi"),
        format!("echo \"{BUILT_REMOVAL_MARKER}\""),
    ]
    .join("\n");
}

/// The exports the shutdown arm's test reads for one phase.
pub fn stop_environment(phase: &str) -> Vec<String> {
    return vec![
        format!("export CLI_GIT_ZFS_STOP_POOL={POOL}"),
        format!("export CLI_GIT_ZFS_STOP_SBIN={OPEN_ZFS_SBIN}"),
        format!("export CLI_GIT_ZFS_STOP_CHECKOUT={CHECKOUT_PATH}"),
        format!("export CLI_GIT_ZFS_STOP_CHECKOUT_DATASET={CHECKOUT_DATASET}"),
        format!("export CLI_GIT_ZFS_STOP_CONTAINER={CONTAINER_DATASET}"),
        format!("export CLI_GIT_ZFS_STOP_PHASE={phase}"),
    ];
}

/// The guest script that runs one shutdown phase.
pub fn stop_phase_script(
    hostname: &str,
    phase: &str,
) -> String {
    let log: String = format!("guest-step19-stop-{phase}.log");
    let mut lines: Vec<String> = arm_environment(hostname);
    lines.extend(stop_environment(phase));
    lines.extend([
        format!(
            "if {} cargo nextest run --release --locked --test native_binary --features test-only-switches --no-fail-fast --no-capture {STOP_TEST} > /root/{log} 2>&1; then status=0; else status=$?; fi",
            guest_build_words()
        ),
        format!("tail --lines=200 /root/{log}"),
        String::from("test \"$status\" = 0"),
        format!("grep --quiet --extended-regexp '^ *PASS .*{STOP_TEST}' /root/{log}"),
    ]);
    return lines.join("\n");
}

/// The guest script that ends the arm's holder unit.
pub fn end_holder_script() -> String {
    return [
        String::from("set -eu"),
        format!("systemctl stop {HOLDER_UNIT} > /dev/null 2>&1 || true"),
        format!("systemctl reset-failed {HOLDER_UNIT} > /dev/null 2>&1 || true"),
        String::from("echo \"STEP19-STOP holder=ended-by-the-driver\""),
    ]
    .join("\n");
}
