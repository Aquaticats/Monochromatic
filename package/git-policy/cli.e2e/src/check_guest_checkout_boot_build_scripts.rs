//! What:
//!  The build,
//!  harness and single guest test scripts of the checkout boot driver.
//! Why:
//!  Both source builds run detached under one swap file,
//!  and every arm is one library test started with this shared environment.

/// Import the guest paths the build and arm scripts spell.
/// What:
///     `CRATE_DIRECTORY` is `/opt/git-policy-cli-step19`,
///     where the pushed source snapshot is unpacked in the guest;
///     `CRATE_PACKAGE` is the `package/git-policy/cli` folder inside it,
///     where cargo runs;
///     `GUEST_VARIABLE` is `CLI_GIT_ZFS_STEP19_GUEST`,
///     the variable every arm reads so a stray run refuses;
///     `OPEN_ZFS_PATH` and `OPEN_ZFS_LIBRARY` are the program and library folders of the guest's OpenZFS 2.4.4 build.
/// Why:
///     The scripts here spell every cargo and arm command with those exact guest paths,
///     so they read the same constants the guest tests assert rather than typing the folders again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { crateDirectory, cratePackage, guestVariable, openZfsLibrary, openZfsPath } from './fixture.ts';
/// ```
use crate::check_guest_checkout_boot_constants::{
    CRATE_DIRECTORY,
    CRATE_PACKAGE,
    GUEST_VARIABLE,
    OPEN_ZFS_LIBRARY,
    OPEN_ZFS_PATH,
};
/// Import the swap file size the guest's builds use.
/// What:
///     `SWAP_GIBIBYTES` is the size in gibibytes of the `/swapfile` the script makes when the guest has none,
///     which the shared guest-bounds module also holds.
/// Why:
///     Building the crate's three targets inside the guest needs more memory than the guest's image gives,
///     so each build script ensures that swap file exists with this shared size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { swapGibibytes } from '../../bin/mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::SWAP_GIBIBYTES;
/// Import the shell words that set a guest build's jobs and codegen units.
/// What:
///     `guest_build_words()` computes the job count and codegen units from the guest's own processors and memory;
///     its sibling fixed `CARGO_BUILD_JOBS=1` kept a large guest on one processor.
/// Why:
///     both build scripts prefix those words to their compiler commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestBuildWords } from './guest-build-shell-words.ts';
/// ```
use crate::guest_build_shell_words::guest_build_words;

/// The log the guest's build writes inside the shared folder.
pub const BUILD_LOG: &str = "guest-step19-build.log";

/// The guest script that pushes the snapshot,
/// builds the release binary and builds the test targets.
pub fn build_guest_script(fresh: bool) -> String {
    let mut lines: Vec<String> = vec![
        String::from("set -eu"),
        String::from(
            "if test -f /mnt/shared/subject.tar.gz; then cp /mnt/shared/subject.tar.gz /root/subject.tar.gz; fi",
        ),
    ];
    if fresh {
        lines.push(format!("rm --recursive --force {CRATE_DIRECTORY}"));
    }
    lines.extend([
        format!("mkdir --parents {CRATE_DIRECTORY}"),
        format!(
            "tar --extract --gzip --file /root/subject.tar.gz --directory {CRATE_DIRECTORY}"
        ),
        format!("cd {CRATE_PACKAGE}"),
        String::from("export PATH=/root/.cargo/bin:$PATH"),
        format!(
            "if ! swapon --show | grep --quiet /swapfile; then fallocate --length {SWAP_GIBIBYTES} /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi"
        ),
        format!(
            "{} cargo build --release --locked --bins > /root/step19-release-build.log 2>&1",
            guest_build_words()
        ),
        String::from("tail --lines=3 /root/step19-release-build.log"),
        format!(
            "{} cargo test --release --locked --lib --features test-only-switches --no-run > /root/step19-test-build.log 2>&1",
            guest_build_words()
        ),
        String::from("tail --lines=3 /root/step19-test-build.log"),
        format!(
            "{} cargo test --release --locked --test native_binary --features test-only-switches --no-run > /root/step19-binary-test-build.log 2>&1",
            guest_build_words()
        ),
        String::from("tail --lines=3 /root/step19-binary-test-build.log"),
        format!(
            "test -x {CRATE_PACKAGE}/target/release/monochromatic-git-policy-cli"
        ),
    ]);
    return lines.join("\n");
}

/// The guest script that builds only the library test harness.
pub fn harness_guest_script() -> String {
    return [
        String::from("set -eu"),
        String::from(
            "if test -f /mnt/shared/subject.tar.gz; then cp /mnt/shared/subject.tar.gz /root/subject.tar.gz; fi",
        ),
        format!(
            "tar --extract --gzip --file /root/subject.tar.gz --directory {CRATE_DIRECTORY}"
        ),
        format!("cd {CRATE_PACKAGE}"),
        String::from("export PATH=/root/.cargo/bin:$PATH"),
        format!(
            "if ! swapon --show | grep --quiet /swapfile; then fallocate --length {SWAP_GIBIBYTES} /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi"
        ),
        format!(
            "{} cargo test --release --locked --lib --features test-only-switches --no-run > /root/step19-test-build.log 2>&1",
            guest_build_words()
        ),
        String::from("tail --lines=3 /root/step19-test-build.log"),
    ]
    .join("\n");
}

/// The export lines every arm of this driver starts with.
pub fn arm_environment(hostname: &str) -> Vec<String> {
    return vec![
        String::from("set -eu"),
        format!("cd {CRATE_PACKAGE}"),
        format!("export PATH=/root/.cargo/bin:{OPEN_ZFS_PATH}"),
        format!("export LD_LIBRARY_PATH={OPEN_ZFS_LIBRARY}"),
        format!("export {GUEST_VARIABLE}={hostname}"),
    ];
}

/// The script that runs one library test by its exact name inside the guest.
pub fn one_guest_test_script(
    hostname: &str,
    test: &str,
    environment: &[String],
    log: &str,
) -> String {
    let mut lines: Vec<String> = arm_environment(hostname);
    lines.extend(environment.iter().cloned());
    lines.extend([
        format!(
            "if cargo test --release --lib --locked --features test-only-switches -- --exact {test} --nocapture > /root/{log} 2>&1; then status=0; else status=$?; fi"
        ),
        format!("tail --lines=80 /root/{log}"),
        String::from("test \"$status\" = 0"),
        format!("grep --quiet \"^test {test} ... ok\" /root/{log}"),
    ]);
    return lines.join("\n");
}
