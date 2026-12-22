//! What:
//!  The two guest scripts the removal-lineage driver runs and the names,
//!  pools and folders they mention.
//! Why:
//!  The scripts stay data strings for the remote shell,
//!  never local shell commands;
//!  one module holds every pool,
//!  variable and path so the build and arm script cannot disagree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const CRATE_DIR = '/opt/removal-lineage-proof';
//! export function buildScript(): string { ... }
//! export function armScript({ name }): string { ... }
//! ```

// What: The shared shell-quote helper and swap size constant.
// Why: Both scripts reuse the captured quoting and swap sizing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { shellQuote } from '../bin/mvm-guest-command-line.ts';
// import { SWAP_GIBIBYTES } from '../bin/mvm-guest-bounds.ts';
// ```
use git_policy_cli_container_tests::guest_options_bounds::SWAP_GIBIBYTES;
use git_policy_cli_container_tests::guest_script_script_text::shell_quote;

// What: The arm command lines and marker table.
// Why: The arm script embeds one command line per binary and one grep per claim.
//
// In TS you'd write (pseudocode):
// ```ts
// import { armCommandLine, expectedMarkers } from './removal-lineage-proof-guest-arms-fixture.ts';
// ```
use crate::check_guest_removal_lineage_arm_table::{
    RemovalLineageBinary,
    arm_command_line,
    expected_markers,
};

/// Where the wrapper tree is unpacked and built inside the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CRATE_DIR = '/opt/removal-lineage-proof';
/// ```
pub const CRATE_DIR: &str = "/opt/removal-lineage-proof";

/// The log the arm output is copied to in the guest's shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const ARM_LOG = 'removal-lineage-arm.log';
/// ```
pub const ARM_LOG: &str = "removal-lineage-arm.log";

/// The word a returning test binary prints at the start of a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SKIP_WORD = 'SKIPPED';
/// ```
pub const SKIP_WORD: &str = "SKIPPED";

// What: The environment variable and pool constants for each guest arm.
// Why: The script exports one isolated pool and root per arm.
//
// In TS you'd write (pseudocode):
// ```ts
// const GUEST_VARIABLE = 'CLI_GIT_ZFS_REMOVAL_LINEAGE_GUEST';
// const POOL = 'zfsstep14';
// // ... one pair for each arm
// ```
const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_REMOVAL_LINEAGE_GUEST";
const POOL: &str = "zfsstep14";
const FIXTURE_ROOT: &str = "/var/lib/zfs-step-14-fixture";
const RESUME_GUEST_VARIABLE: &str = "CLI_GIT_ZFS_REMOVAL_RESUME_GUEST";
const RESUME_POOL: &str = "zfsstep14resume";
const RESUME_ROOT: &str = "/var/lib/zfs-step-14-resume-fixture";
const DESTRUCTION_GUEST_VARIABLE: &str = "CLI_GIT_ZFS_REMOVAL_DESTRUCTION_GUEST";
const DESTRUCTION_POOL: &str = "zfsstep15destruction";
const DESTRUCTION_ROOT: &str = "/var/lib/zfs-step-15-destruction-fixture";
const COMPLETION_GUEST_VARIABLE: &str = "CLI_GIT_ZFS_REMOVAL_COMPLETION_GUEST";
const COMPLETION_POOL: &str = "zfsstep16completion";
const COMPLETION_ROOT: &str = "/var/lib/zfs-step-16-completion-fixture";
const CANCEL_GUEST_VARIABLE: &str = "CLI_GIT_ZFS_CANCEL_GUEST";
const CANCEL_POOL: &str = "zfsstep17cancel";
const CANCEL_ROOT: &str = "/var/lib/zfs-step-17-cancel-fixture";
const FINISH_GUEST_VARIABLE: &str = "CLI_GIT_ZFS_REMOVAL_FINISH_GUEST";
const FINISH_POOL: &str = "zfsstep16finish";
const FINISH_ROOT: &str = "/var/lib/zfs-step-16-finish-fixture";
const REFUSAL_GUEST_VARIABLE: &str = "CLI_GIT_ZFS_REMOVAL_REFUSAL_GUEST";
const REFUSAL_POOL: &str = "removal-refusal";
const REFUSAL_ROOT: &str = "/var/lib/removal-refusal-fixture";
const REFUSAL_CHECKOUT: &str = "/root/removal-refusal-checkout";

/// The OpenZFS prefix installed by the guest recipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPENZFS_PREFIX = '/opt/openzfs-2.4.4';
/// ```
const OPENZFS_PREFIX: &str = "/opt/openzfs-2.4.4";

/// The guest `PATH` that finds the installed OpenZFS tools first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPENZFS_PATH = `${OPENZFS_PREFIX}/sbin:${OPENZFS_PREFIX}/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;
/// ```
fn openzfs_path() -> String {
    // Join the prefix folders before the standard search folders.
    // Why: The guest recipe installed zpool and zfs under the custom prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${OPENZFS_PREFIX}/sbin:${OPENZFS_PREFIX}/bin:...`;
    // ```
    return format!(
        "{OPENZFS_PREFIX}/sbin:{OPENZFS_PREFIX}/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
    );
}

// What: The export lines setting one guest variable, pool, prefix and root per arm.
// Why: Every arm builds its own pools and must never touch the host or another arm.
//
// In TS you'd write (pseudocode):
// ```ts
// function armEnvironmentLines({ name }): readonly string[] { ... }
// ```
fn arm_environment_lines(name: &str) -> Vec<String> {
    // Build each export in the exact order the arms read them.
    // Why: The guest script's variable order is part of the captured command data.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [ `export ...=${name}`, ... ];
    // ```
    return vec![
        format!("export {GUEST_VARIABLE}={name}"),
        format!("export CLI_GIT_ZFS_REMOVAL_LINEAGE_POOL={POOL}"),
        format!("export CLI_GIT_ZFS_REMOVAL_LINEAGE_PREFIX={OPENZFS_PREFIX}"),
        format!("export CLI_GIT_ZFS_REMOVAL_LINEAGE_ROOT={FIXTURE_ROOT}"),
        format!("export {RESUME_GUEST_VARIABLE}={name}"),
        format!("export CLI_GIT_ZFS_REMOVAL_RESUME_POOL={RESUME_POOL}"),
        format!("export CLI_GIT_ZFS_REMOVAL_RESUME_PREFIX={OPENZFS_PREFIX}"),
        format!("export CLI_GIT_ZFS_REMOVAL_RESUME_ROOT={RESUME_ROOT}"),
        format!("export {DESTRUCTION_GUEST_VARIABLE}={name}"),
        format!("export CLI_GIT_ZFS_REMOVAL_DESTRUCTION_POOL={DESTRUCTION_POOL}"),
        format!("export CLI_GIT_ZFS_REMOVAL_DESTRUCTION_PREFIX={OPENZFS_PREFIX}"),
        format!("export CLI_GIT_ZFS_REMOVAL_DESTRUCTION_ROOT={DESTRUCTION_ROOT}"),
        format!("export {COMPLETION_GUEST_VARIABLE}={name}"),
        format!("export CLI_GIT_ZFS_REMOVAL_COMPLETION_POOL={COMPLETION_POOL}"),
        format!("export CLI_GIT_ZFS_REMOVAL_COMPLETION_PREFIX={OPENZFS_PREFIX}"),
        format!("export CLI_GIT_ZFS_REMOVAL_COMPLETION_ROOT={COMPLETION_ROOT}"),
        format!("export {CANCEL_GUEST_VARIABLE}={name}"),
        format!("export CLI_GIT_ZFS_CANCEL_POOL={CANCEL_POOL}"),
        format!("export CLI_GIT_ZFS_CANCEL_PREFIX={OPENZFS_PREFIX}"),
        format!("export CLI_GIT_ZFS_CANCEL_ROOT={CANCEL_ROOT}"),
        format!("export {FINISH_GUEST_VARIABLE}={name}"),
        format!("export CLI_GIT_ZFS_REMOVAL_FINISH_POOL={FINISH_POOL}"),
        format!("export CLI_GIT_ZFS_REMOVAL_FINISH_PREFIX={OPENZFS_PREFIX}"),
        format!("export CLI_GIT_ZFS_REMOVAL_FINISH_ROOT={FINISH_ROOT}"),
        format!("export {REFUSAL_GUEST_VARIABLE}={name}"),
        format!("export CLI_GIT_ZFS_SWEEP_POOL={REFUSAL_POOL}"),
        format!("export CLI_GIT_ZFS_SWEEP_SBIN={OPENZFS_PREFIX}/sbin"),
        format!("export CLI_GIT_ZFS_SWEEP_CHECKOUT={REFUSAL_CHECKOUT}"),
    ];
}

/// The script the guest runs to unpack and build the crate and its tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function buildScript(): string;
/// ```
pub fn build_script() -> String {
    // Assemble the captured build lines in guest execution order.
    // Why: The guest unpacks the shared tarball, makes file-backed pools, swaps and builds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [ 'set -eu', ... ].join('\n');
    // ```
    let lines: Vec<String> = vec![
        String::from("set -eu"),
        String::from("test -f /mnt/shared/subject.tar.gz"),
        String::from("cp /mnt/shared/subject.tar.gz /root/subject.tar.gz"),
        format!("rm --recursive --force {CRATE_DIR}"),
        format!("mkdir --parents {CRATE_DIR}"),
        format!("tar --extract --gzip --file /root/subject.tar.gz --directory {CRATE_DIR}"),
        format!("mkdir --parents {REFUSAL_ROOT}"),
        format!("mkdir --parents {CANCEL_ROOT}"),
        format!(
            "if ! {OPENZFS_PREFIX}/sbin/zpool list -H -o name {CANCEL_POOL} > /dev/null 2>&1; then"
        ),
        format!("  truncate --size 1G {CANCEL_ROOT}/pool.img"),
        format!(
            "  {OPENZFS_PREFIX}/sbin/zpool create -f -O mountpoint=none {CANCEL_POOL} {CANCEL_ROOT}/pool.img"
        ),
        String::from("fi"),
        format!("mkdir --parents {REFUSAL_CHECKOUT}"),
        format!(
            "if ! {OPENZFS_PREFIX}/sbin/zpool list -H -o name {REFUSAL_POOL} > /dev/null 2>&1; then"
        ),
        format!("  truncate --size 1G {REFUSAL_ROOT}/pool.img"),
        format!(
            "  {OPENZFS_PREFIX}/sbin/zpool create -f -O mountpoint=none {REFUSAL_POOL} {REFUSAL_ROOT}/pool.img"
        ),
        String::from("fi"),
        format!("cd {CRATE_DIR}/package/git-policy/cli"),
        String::from("export PATH=/root/.cargo/bin:$PATH"),
        String::from("df --human-readable / /mnt/shared"),
        String::from("free"),
        format!(
            "if ! swapon --show | grep --quiet /swapfile; then fallocate --length {SWAP_GIBIBYTES} /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi"
        ),
        String::from("free"),
        String::from(
            "cargo build --release --tests --locked --features test-only-switches --jobs 1",
        ),
    ];
    // Join the script lines with real newlines.
    // Why: The remote shell reads one script text without a trailing newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines.join('\n');
    // ```
    return lines.join("\n");
}

/// The script the guest runs to perform every arm and clean up its pools.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function armScript({ name }: { name: string }): string;
/// ```
pub fn arm_script(name: &str) -> String {
    // Start with shell strictness, the OpenZFS path and every arm export.
    // Why: No arm may open the host device or share a pool with another arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = ['set -eu', `export PATH=...`, ...armEnvironmentLines({ name })];
    // ```
    let mut lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("export PATH={}:/root/.cargo/bin:$PATH", openzfs_path()),
    ];
    lines.extend(arm_environment_lines(name));
    // Change into the unpacked crate and run both nextest commands into one log.
    // Why: The log is copied to the shared folder before any assertion and tails its end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`cd ${CRATE_DIR}/package/git-policy/cli`);
    // lines.push(`if ${armCommandLine({ binary: 'lib' })} > /root/${ARM_LOG} 2>&1; then status=0; else status=$?; fi`);
    // ...
    // ```
    lines.push(format!("cd {CRATE_DIR}/package/git-policy/cli"));
    lines.push(format!(
        "if {} > /root/{ARM_LOG} 2>&1; then status=0; else status=$?; fi",
        arm_command_line(RemovalLineageBinary::Lib)
    ));
    lines.push(format!("cp /root/{ARM_LOG} /mnt/shared/{ARM_LOG} || true"));
    lines.push(format!("tail --lines=120 /root/{ARM_LOG}"));
    lines.push(format!(
        "if {} >> /root/{ARM_LOG} 2>&1; then refusal=0; else refusal=$?; fi",
        arm_command_line(RemovalLineageBinary::NativeBinary)
    ));
    lines.push(format!("cp /root/{ARM_LOG} /mnt/shared/{ARM_LOG} || true"));
    lines.push(format!("tail --lines=60 /root/{ARM_LOG}"));
    lines.push(String::from("test \"$status\" = 0"));
    lines.push(String::from("test \"$refusal\" = 0"));
    // Refuse a log that holds the skip word and grep every expected marker.
    // Why: A returning test binary and a missing claim line must fail the arm run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`if grep --quiet '^${SKIP_WORD}' /root/${ARM_LOG}; then ...`);
    // for (const marker of expectedMarkers()) lines.push(`grep --quiet --fixed-strings ${shellQuote(marker)} /root/${ARM_LOG}`);
    // ```
    lines.push(format!(
        "if grep --quiet '^{SKIP_WORD}' /root/{ARM_LOG}; then echo 'the arm returned without running'; exit 1; fi"
    ));
    for marker in expected_markers() {
        lines.push(format!(
            "grep --quiet --fixed-strings {} /root/{ARM_LOG}",
            shell_quote(marker.as_str())
        ));
    }
    lines.push(format!("cp /root/{ARM_LOG} /mnt/shared/{ARM_LOG}"));
    // Destroy every arm's pool and remove its file and folder even on failure.
    // Why: A guest reused by another run must start with no pool left behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`zpool destroy -f ${POOL} 2>/dev/null || true`, ...);
    // ```
    lines.push(format!("zpool destroy -f {POOL} 2>/dev/null || true"));
    lines.push(format!("rm --force {FIXTURE_ROOT}/pool.img 2>/dev/null || true"));
    lines.push(format!("zpool destroy -f {RESUME_POOL} 2>/dev/null || true"));
    lines.push(format!("rm --force {RESUME_ROOT}/pool.img 2>/dev/null || true"));
    lines.push(format!("rmdir {RESUME_ROOT} 2>/dev/null || true"));
    lines.push(format!("zpool destroy -f {DESTRUCTION_POOL} 2>/dev/null || true"));
    lines.push(format!("rm --force {DESTRUCTION_ROOT}/pool.img 2>/dev/null || true"));
    lines.push(format!("zpool destroy -f {COMPLETION_POOL} 2>/dev/null || true"));
    lines.push(format!("rm --force {COMPLETION_ROOT}/pool.img 2>/dev/null || true"));
    lines.push(format!("rmdir {COMPLETION_ROOT} 2>/dev/null || true"));
    lines.push(format!("zpool destroy -f {CANCEL_POOL} 2>/dev/null || true"));
    lines.push(format!("rm --force {CANCEL_ROOT}/pool.img 2>/dev/null || true"));
    lines.push(format!("zpool destroy -f {FINISH_POOL} 2>/dev/null || true"));
    lines.push(format!("rm --force {FINISH_ROOT}/pool.img 2>/dev/null || true"));
    lines.push(format!("rmdir {FINISH_ROOT} 2>/dev/null || true"));
    // Return the joined remote command data.
    // Why: The guest receives one script argument for its shell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines.join('\n');
    // ```
    return lines.join("\n");
}
