//! What:
//!  Pushes this checkout into the guest and builds one crate test suite there.
//! Why:
//!  The adoption,
//!  add and batch suites read fixed guest folders and compiler logs,
//!  and one build job with a swap file keeps the build inside the guest.

/// Import the resolved adoption guest target.
///
/// What:
///     `AdoptionGuestTarget` pairs the backend record with the script words resolved for it;
///     its sibling a bare `GuestBackend` lacks the words the build script reads.
/// Why:
///     the build pushes the snapshot to the target's backend and reads the target's words in the script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AdoptionGuestTarget } from './check-guest-adoption-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// Import the detached-step starter this build runs through.
///
/// What:
///     `detached_step` starts one script that outlives its start command and waits for its status line;
///     its sibling `guest_script` would hold the host command open through the whole build.
/// Why:
///     the crate build outlives the host command's time bound and must run detached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { detachedStep } from './check-guest-adoption-detached.ts';
/// ```
use crate::check_guest_adoption_detached::detached_step;
/// Import the build's guest folder and timeout fixture values.
///
/// What:
///     `BUILD_FINISH_MARGIN_MILLISECONDS` is the host's extra wait past the build's own bound,
///     `CRATE_BUILD_TIMEOUT_MILLISECONDS` the cold build's bound,
///     and `CRATE_DIRECTORY` where the crate is unpacked in the guest;
///     their sibling literals here would drift from the adoption fixture.
/// Why:
///     the build script unpacks into that folder and the step is bounded by those timeouts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   BUILD_FINISH_MARGIN_MILLISECONDS, CRATE_BUILD_TIMEOUT_MILLISECONDS, CRATE_DIRECTORY,
/// } from './check-guest-adoption-fixture.ts';
/// ```
use crate::check_guest_adoption_fixture::{
    BUILD_FINISH_MARGIN_MILLISECONDS,
    CRATE_BUILD_TIMEOUT_MILLISECONDS,
    CRATE_DIRECTORY,
};
/// Import the shell words that set a guest build's jobs and codegen units.
/// What:
///     `guest_build_words()` computes the job count and codegen units from the guest's own processors and memory;
///     its sibling fixed `CARGO_BUILD_JOBS=1` kept a large guest on one processor.
/// Why:
///     the build script prefixes those words to its compiler command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestBuildWords } from './guest-build-shell-words.ts';
/// ```
use crate::guest_build_shell_words::guest_build_words;
/// Import the snapshot pusher that copies the checkout into the guest.
///
/// What:
///     `push_worktree_snapshot` archives the worktree at the package folder and hands it to the guest's shared folder;
///     its sibling running a host copy would need the guest's filesystem present on the host.
/// Why:
///     the guest builds the pushed checkout rather than its own copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushWorktreeSnapshot } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::push_worktree_snapshot;
/// Import the injectable process boundary the guest commands run through.
///
/// What:
///     `ProgramRunner` is the trait whose real implementation starts host processes and whose fake records them;
///     its sibling calling the operating system directly would make the build untestable without a guest.
/// Why:
///     the build passes a runner through its snapshot push and detached step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the swap-file size the guest build uses.
///
/// What:
///     `SWAP_GIBIBYTES` is the size in gibibytes of the swap file the guest makes before building;
///     its sibling a literal here would drift from the shared bounds the other guest drivers read.
/// Why:
///     the build script's `fallocate` line sizes the swap file from this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SWAP_GIBIBYTES } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::SWAP_GIBIBYTES;
/// Import the record of a guest's name and log folder.
///
/// What:
///     `GuestFacts` holds the guest's `mvm` name and the host log folder its commands write to;
///     its sibling passing the two strings separately would let them drift apart.
/// Why:
///     the snapshot push and the detached step read the guest facts from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestFacts } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// Import the record of the guest name and log folder this run chose.
///
/// What:
///     `GuestChosen` holds the guest's name and the folder its host logs go in;
///     its sibling passing the two strings separately would let them drift apart.
/// Why:
///     the build's snapshot push and detached step read the guest name and log folder from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the refusal type this build answers on a failed step.
///
/// What:
///     `GuestScriptRefusal` carries the refusal's class name and its sentence;
///     its sibling a bare `String` would lose the class name captured refusals compare.
/// Why:
///     the build's errors leave this function in that shared type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the quoting helper for one single-quoted shell word.
///
/// What:
///     `shell_quote` quotes one text as one single-quoted shell word;
///     its sibling raw interpolation would let a space in the folder path split the word.
/// Why:
///     the script pastes the crate folder,
///     compiler log and Rust toolchain words into shell commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellQuote } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::shell_quote;
/// Import the shared-folder preparation state the detached step hands on.
///
/// What:
///     `PreparedGuests` records which guests already have a shared folder so it is made once;
///     its sibling passing a fresh value each step would re-create the folder.
/// Why:
///     the detached step makes the guest's shared folder only once through this state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedGuests } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the lines that give a guest its Rust toolchain.
///
/// What:
///     `guest_rust_toolchain_lines_of` writes the shell lines that use the toolchain an mvm image already holds,
///     and install it with `rustup` when the image holds none or another release.
/// Why:
///     the guest compiles the wrapper,
///     and an image with the dev tools saves it the download.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestRustToolchainLinesOf } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::remote_prepare_dev_tools::guest_rust_toolchain_lines_of;
/// Import the reader of the repository's pinned rented-machine tool versions.
///
/// What:
///     `repository_rented_machine_pins` reads the Rust toolchain pin from the repository's pins record;
///     its sibling a hard-coded toolchain here would drift from what the repository pins.
/// Why:
///     the build script installs the pinned Rust toolchain in the guest before compiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repositoryRentedMachinePins } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::remote_prepare_machine_pins::repository_rented_machine_pins;
/// Import the borrowed filesystem path type for the package folder.
///
/// What:
///     `Path` is a borrowed filesystem path whose owned sibling is `PathBuf`;
///     its sibling a `String` would keep the platform separator in the path text.
/// Why:
///     the snapshot push only lends the package folder path to the archiver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;

/// Which checkout and compiler log one build uses.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CrateBuildSuite {
    /// The adoption suite's own checkout.
    Adoption,
    /// The add tests' own checkout.
    Add,
    /// The batch tests' own checkout.
    Batch,
}

/// The three guest locations one build suite reads and writes.
struct BuildLocations {
    /// The directory the snapshot unpacks into.
    directory: &'static str,
    /// The compiler log inside the guest.
    compiler_log: &'static str,
    /// The detached step log inside the guest's shared folder.
    host_log: &'static str,
    /// The compile command the suite runs.
    compile: &'static str,
}

/// The locations and compile command for one suite.
fn locations_of(suite: CrateBuildSuite) -> BuildLocations {
    return match suite {
        CrateBuildSuite::Adoption => BuildLocations {
            directory: CRATE_DIRECTORY,
            compiler_log: "/root/adoption-build.log",
            host_log: "guest-crate-build.log",
            compile: "cargo build --release --test native_binary --locked --features test-only-switches",
        },
        CrateBuildSuite::Add => BuildLocations {
            directory: "/opt/zfs-step-10-repo",
            compiler_log: "/root/step10-wrapper-build.log",
            host_log: "step10-wrapper-build.log",
            compile: "cargo build --release --test native_binary --locked --features test-only-switches",
        },
        CrateBuildSuite::Batch => BuildLocations {
            directory: "/opt/zfs-step-16-batch-repo",
            compiler_log: "/root/step16-wrapper-build.log",
            host_log: "step16-wrapper-build.log",
            compile: "cargo test --release --locked --features test-only-switches --lib --no-run",
        },
    };
}

/// Push this checkout into the guest and build one crate test suite there.
pub fn build_in_guest<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    package_root: &Path,
    suite: CrateBuildSuite,
) -> Result<(), GuestScriptRefusal> {
    let locations: BuildLocations = locations_of(suite);
    let pins = match repository_rented_machine_pins() {
        Ok(found) => found,
        Err(error) => {
            return Err(GuestScriptRefusal::plain(error.message().to_owned()));
        }
    };
    let facts: GuestFacts = GuestFacts {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
    push_worktree_snapshot(runner, &target.backend, &facts, package_root)?;
    let directory_quote: String = shell_quote(locations.directory);
    let compiler_log_quote: String = shell_quote(locations.compiler_log);
    let mut script_lines: Vec<String> = vec![
        String::from("set -eu"),
        String::from(
            "if test -f /mnt/shared/subject.tar.gz; then cp /mnt/shared/subject.tar.gz /root/subject.tar.gz; fi",
        ),
        format!("rm --recursive --force {directory_quote}"),
        format!("mkdir --parents {directory_quote}"),
        format!("tar --extract --gzip --file /root/subject.tar.gz --directory {directory_quote}"),
        format!("cd {directory_quote}/package/git-policy/cli"),
    ];
    script_lines.extend(guest_rust_toolchain_lines_of(pins.rust.as_str()));
    script_lines.extend(vec![
        String::from("rustc --version"),
        String::from("cargo nextest --version"),
        format!(
            "if ! swapon --show | grep --quiet /swapfile; then fallocate --length {SWAP_GIBIBYTES} /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi"
        ),
        format!(
            "if {} {} > {compiler_log_quote} 2>&1; then status=0; else status=$?; fi",
            guest_build_words(),
            locations.compile
        ),
        format!("tail --lines=30 {compiler_log_quote}"),
        String::from("exit \"$status\""),
    ]);
    let script: String = script_lines.join("\n");
    let _pulled: String = detached_step(
        runner,
        prepared,
        target,
        chosen,
        script.as_str(),
        locations.host_log,
        CRATE_BUILD_TIMEOUT_MILLISECONDS,
        CRATE_BUILD_TIMEOUT_MILLISECONDS + BUILD_FINISH_MARGIN_MILLISECONDS,
    )?;
    return Ok(());
}
