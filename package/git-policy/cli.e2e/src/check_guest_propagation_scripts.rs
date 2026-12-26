//! What:
//!  The two shell scripts the propagation guest driver runs inside the guest.
//! Why:
//!  The TypeScript driver builds them as arrays of lines,
//!  and the detached step quotes them into its `.step.sh` files,
//!  so their exact lines decide the captured artifact bytes.

/// Import the shared OpenZFS search path.
/// What:
///     `OPEN_ZFS_PATH` is the adoption fixture's OpenZFS 2.4.4 path string.
/// Why:
///     The propagation run script prepends the Rust toolchain bin folder to this same path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OPEN_ZFS_PATH } from './check_guest_adoption_fixture.ts';
/// ```
use crate::check_guest_adoption_fixture::OPEN_ZFS_PATH;

/// Import the propagation constants the scripts name.
/// What:
///     These are the crate folder,
///     checkout,
///     pool,
///     guest variable,
///     prefix and arm log name.
/// Why:
///     Both scripts export and name the host-side fixed locations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHECKOUT, CRATE_DIRECTORY, GUEST_VARIABLE, OPEN_ZFS_PREFIX, POOL, ARM_LOG } from './check_guest_propagation_fixture.ts';
/// ```
use crate::check_guest_propagation_fixture::{
    ARM_LOG,
    CHECKOUT,
    CRATE_DIRECTORY,
    GUEST_VARIABLE,
    OPEN_ZFS_PREFIX,
    POOL,
};

/// Import the shared swap file size word.
/// What:
///     `SWAP_GIBIBYTES` is the `6G` size the guest recipe uses for swap.
/// Why:
///     The build script adds the same swap before compiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SWAP_GIBIBYTES = '6G';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::SWAP_GIBIBYTES;

/// Import the shell words that set a guest build's jobs and codegen units.
/// What:
///  `guest_build_words()` computes the job count and codegen units from the guest's own processors and memory;
///  its sibling fixed `CARGO_BUILD_JOBS=2` kept a large guest on two processors.
/// Why:
///  the build script prefixes those words to its compiler command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestBuildWords } from './guest-build-shell-words.ts';
/// ```
use crate::guest_build_shell_words::guest_build_words;

/// What:
///  The script that unpacks and compiles the wrapper's library tests in the guest.
/// Why:
///  The build step starts this script detached and waits on its log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = ['set -eu', ...].join('\n');
/// ```
pub fn build_script() -> String {
    // Build the exact lines the TypeScript driver joins with newlines.
    // Why: The detached `.step.sh` quotes these bytes, so any changed line
    // changes the captured artifact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = ['set -eu', ...];
    // return lines.join('\n');
    // ```
    return [
        String::from("set -eu"),
        String::from(
            "if test -f /mnt/shared/subject.tar.gz; then cp /mnt/shared/subject.tar.gz /root/subject.tar.gz; fi",
        ),
        format!(
            "if test -d {CRATE_DIRECTORY}/package/git-policy/cli/target; then rm --recursive --force /root/target-kept; mv {CRATE_DIRECTORY}/package/git-policy/cli/target /root/target-kept; fi"
        ),
        format!("rm --recursive --force {CRATE_DIRECTORY}"),
        format!("mkdir --parents {CRATE_DIRECTORY}"),
        format!(
            "tar --extract --gzip --file /root/subject.tar.gz --directory {CRATE_DIRECTORY}"
        ),
        format!(
            "if test -d /root/target-kept; then mv /root/target-kept {CRATE_DIRECTORY}/package/git-policy/cli/target; fi"
        ),
        format!("cd {CRATE_DIRECTORY}/package/git-policy/cli"),
        String::from("export PATH=/root/.cargo/bin:$PATH"),
        format!(
            "if ! swapon --show | grep --quiet /swapfile; then fallocate --length {SWAP_GIBIBYTES} /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi"
        ),
        format!(
            "{} cargo test --release --lib --no-run --locked --features test-only-switches > /root/propagation-build.log 2>&1",
            guest_build_words()
        ),
        String::from("tail --lines=3 /root/propagation-build.log"),
    ]
    .join("\n");
}

/// What:
///  The script that runs the propagation arm and copies its evidence logs to the shared folder.
/// Why:
///  The run step starts this script detached and pulls the evidence afterward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = ['set -eu', ...].join('\n');
/// ```
pub fn run_script(guest_name: &str) -> String {
    // Build the exact lines the TypeScript driver joins with newlines.
    // Why: The global guest variable carries the chosen guest name into the
    // arm, and the script refuses a skipped arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = ['set -eu', `export ${GUEST_VARIABLE}=${chosen.name}`, ...];
    // return lines.join('\n');
    // ```
    return [
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH}:/root/.cargo/bin:$PATH"),
        format!("export {GUEST_VARIABLE}={guest_name}"),
        format!("export CLI_GIT_ZFS_PROPAGATION_POOL={POOL}"),
        format!("export CLI_GIT_ZFS_PROPAGATION_CHECKOUT={CHECKOUT}"),
        format!("export CLI_GIT_ZFS_PROPAGATION_PREFIX={OPEN_ZFS_PREFIX}"),
        format!("cd {CRATE_DIRECTORY}/package/git-policy/cli"),
        format!("zpool destroy -f {POOL} 2>/dev/null || true"),
        format!(
            "if cargo nextest run --release --locked --features test-only-switches --lib --run-ignored all --no-capture --status-level all --filterset \"test(the_propagation_guest_arm_tests)\" > /root/{ARM_LOG} 2>&1; then status=0; else status=$?; fi"
        ),
        format!("tail --lines=80 /root/{ARM_LOG}"),
        String::from("test \"$status\" = 0"),
        format!(
            "if grep --quiet '^SKIPPED' /root/{ARM_LOG}; then echo 'the arm returned without running'; exit 1; fi"
        ),
        format!("cp /root/{ARM_LOG} /mnt/shared/{ARM_LOG}"),
        String::from(
            "cp /root/propagation-gate.log /mnt/shared/propagation-gate.log 2>/dev/null || true",
        ),
    ]
    .join("\n");
}

/// Sidecar tests for the propagation guest scripts.
#[cfg(test)]
#[path = "check_guest_propagation_scripts_tests.rs"]
mod tests;
