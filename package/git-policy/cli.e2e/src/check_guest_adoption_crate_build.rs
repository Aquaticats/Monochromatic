//! What:
//!  Pushes this checkout into the guest and builds one crate test suite there.
//! Why:
//!  The adoption,
//!  add and batch suites read fixed guest folders and compiler logs,
//!  and one build job with a swap file keeps the build inside the guest.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_adoption_detached::detached_step;
use crate::check_guest_adoption_fixture::{
    BUILD_FINISH_MARGIN_MILLISECONDS,
    CRATE_BUILD_TIMEOUT_MILLISECONDS,
    CRATE_DIRECTORY,
};
use git_policy_cli_container_tests::guest_execution_host_command::push_worktree_snapshot;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_options_bounds::SWAP_GIBIBYTES;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_script_text::shell_quote;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_container_tests::remote_prepare_dev_tools::guest_rust_toolchain_lines_of;
use git_policy_cli_container_tests::remote_prepare_machine_pins::repository_rented_machine_pins;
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
        format!(
            "tar --extract --gzip --file /root/subject.tar.gz --directory {directory_quote}"
        ),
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
            "if CARGO_BUILD_JOBS=1 {} > {compiler_log_quote} 2>&1; then status=0; else status=$?; fi",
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
