//! Container bounds,
//! identity and image helper tests of the gate program.

use std::path::PathBuf;

use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::DiskWeightOptions;

use git_policy_cli_container_tests::remote_prepare_machine_constants::RENTED_BTRFS_ROOT;
use git_policy_cli_container_tests::remote_verdict_program_bounds::{
    clippy_toolchain_arguments,
    container_bounds_for_cpus,
    container_bounds_of,
    fixture_root_arguments,
    gate_container_arguments_of,
    gate_image_tag_of,
    rented_machine_processor_count,
};
use git_policy_cli_container_tests::remote_verdict_program_operations::{
    ProgramContainerBounds,
    SyscallProfile,
};
use git_policy_cli_container_tests::remote_verdict_script_constants::GATE_SNAPSHOT_ARCHIVE;

use crate::remote_verdict_support::scratch_dir;

#[test]
fn container_bounds_follow_shared_limits_and_filter_disk_weight() {
    let scratch = scratch_dir("program-bounds");
    let missing_root: PathBuf = scratch.path().join("missing-cgroup-root");
    let profile = SyscallProfile {
        arguments: vec![
            String::from("--env"),
            String::from("CLI_GIT_STATMOUNT_ALLOWED_IN_CONTAINERS=1"),
        ],
        lines: Vec::new(),
    };
    let mut options = DiskWeightOptions {
        environment: None,
        control_group_root: Some(missing_root.as_path()),
        user_id: None,
        rootful: None,
        stderr: None,
    };
    let shared: Vec<String> = vec![
        String::from("--rm"),
        String::from("--init"),
        String::from("--network=none"),
        String::from("--security-opt"),
        String::from("apparmor=unconfined"),
        String::from("--env"),
        String::from("CLI_GIT_STATMOUNT_ALLOWED_IN_CONTAINERS=1"),
    ];
    let mut suite_expected: Vec<String> = shared.clone();
    suite_expected.extend([
        String::from("--memory=4g"),
        String::from("--cpus=4"),
        String::from("--pids-limit=1024"),
        String::from("--blkio-weight=10"),
        String::from("--cgroup-conf=io.weight=10"),
    ]);
    let mut clippy_expected: Vec<String> = shared.clone();
    clippy_expected.extend([
        String::from("--memory=8g"),
        String::from("--cpus=4"),
        String::from("--pids-limit=1024"),
        String::from("--blkio-weight=10"),
        String::from("--cgroup-conf=io.weight=10"),
    ]);
    let complete: ProgramContainerBounds =
        container_bounds_for_cpus(4, true, &profile, &mut options);
    assert_eq!(complete.suite, suite_expected);
    assert_eq!(complete.clippy, clippy_expected);
    let filtered: ProgramContainerBounds =
        container_bounds_for_cpus(4, false, &profile, &mut options);
    let stripped_suite: Vec<String> = suite_expected
        .into_iter()
        .filter(|word| {
            return !word.starts_with("--blkio-weight=")
                && !word.starts_with("--cgroup-conf=io.weight=");
        })
        .collect();
    let stripped_clippy: Vec<String> = clippy_expected
        .into_iter()
        .filter(|word| {
            return !word.starts_with("--blkio-weight=")
                && !word.starts_with("--cgroup-conf=io.weight=");
        })
        .collect();
    assert_eq!(filtered.suite, stripped_suite);
    assert_eq!(filtered.clippy, stripped_clippy);
}

#[test]
fn eight_processors_grow_the_rented_gate_containers_and_suite_memory() {
    let scratch = scratch_dir("program-bounds-eight");
    let missing_root: PathBuf = scratch.path().join("missing-cgroup-root");
    let profile = SyscallProfile {
        arguments: vec![
            String::from("--env"),
            String::from("CLI_GIT_STATMOUNT_ALLOWED_IN_CONTAINERS=1"),
        ],
        lines: Vec::new(),
    };
    let mut options = DiskWeightOptions {
        environment: None,
        control_group_root: Some(missing_root.as_path()),
        user_id: None,
        rootful: None,
        stderr: None,
    };
    let shared: Vec<String> = vec![
        String::from("--rm"),
        String::from("--init"),
        String::from("--network=none"),
        String::from("--security-opt"),
        String::from("apparmor=unconfined"),
        String::from("--env"),
        String::from("CLI_GIT_STATMOUNT_ALLOWED_IN_CONTAINERS=1"),
    ];
    let mut suite_expected: Vec<String> = shared.clone();
    suite_expected.extend([
        String::from("--memory=8g"),
        String::from("--cpus=8"),
        String::from("--pids-limit=2048"),
        String::from("--blkio-weight=10"),
        String::from("--cgroup-conf=io.weight=10"),
    ]);
    let mut clippy_expected: Vec<String> = shared.clone();
    clippy_expected.extend([
        String::from("--memory=8g"),
        String::from("--cpus=8"),
        String::from("--pids-limit=2048"),
        String::from("--blkio-weight=10"),
        String::from("--cgroup-conf=io.weight=10"),
    ]);
    let complete: ProgramContainerBounds =
        container_bounds_for_cpus(8, true, &profile, &mut options);
    assert_eq!(complete.suite, suite_expected);
    assert_eq!(complete.clippy, clippy_expected);
}

#[test]
fn the_gate_program_bounds_read_this_machines_processor_count() {
    let scratch = scratch_dir("program-bounds-this-machine");
    let missing_root: PathBuf = scratch.path().join("missing-cgroup-root");
    let profile = SyscallProfile {
        arguments: Vec::new(),
        lines: Vec::new(),
    };
    let mut options = DiskWeightOptions {
        environment: None,
        control_group_root: Some(missing_root.as_path()),
        user_id: None,
        rootful: None,
        stderr: None,
    };
    let count: u32 = rented_machine_processor_count();
    let system_threads: usize =
        std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
    assert_eq!(
        count,
        u32::try_from(system_threads).expect("processor count fits in u32")
    );
    let actual: ProgramContainerBounds = container_bounds_of(true, &profile, &mut options);
    let injected: ProgramContainerBounds =
        container_bounds_for_cpus(count, true, &profile, &mut options);
    assert_eq!(actual, injected);
}

#[test]
fn program_identity_and_image_helpers_match_the_script_module() {
    assert_eq!(gate_image_tag_of(None), "development");
    assert_eq!(gate_image_tag_of(Some("")), "");
    assert_eq!(gate_image_tag_of(Some("tag")), "tag");
    assert_eq!(
        gate_container_arguments_of("native-HZPg8O", "suite"),
        vec![
            String::from("--name"),
            String::from("gpc-gate-native-HZPg8O-suite"),
            String::from("--label"),
            String::from("dev.monochromatic.git-policy.gate-run=native-HZPg8O"),
        ]
    );
    assert_eq!(
        fixture_root_arguments(),
        vec![
            String::from("--volume"),
            format!("{RENTED_BTRFS_ROOT}:/work/package/git-policy/cli/target/gate-fixtures:rw"),
            String::from("--env"),
            String::from("CLI_GIT_TEST_ROOT=/work/package/git-policy/cli/target/gate-fixtures"),
            String::from("--env"),
            String::from(
                "CLI_GIT_REAL_BTRFS_ROOT=/work/package/git-policy/cli/target/gate-fixtures"
            ),
        ]
    );
    assert_eq!(
        clippy_toolchain_arguments("/x"),
        vec![
            String::from("--security-opt"),
            String::from("label=disable"),
            String::from("--volume"),
            String::from("/x:/toolchain:ro"),
            String::from("--env"),
            String::from(
                "PATH=/toolchain/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
            ),
            String::from("--env"),
            String::from("RUSTC=/toolchain/bin/rustc"),
            String::from("--env"),
            String::from("RUSTDOC=/toolchain/bin/rustdoc"),
        ]
    );
    assert_eq!(GATE_SNAPSHOT_ARCHIVE, "gate-subject.tar.gz");
}

/// What:
///  Checks that the gate's suite container mounts the prepared btrfs folder instead of a tmpfs.
/// Why:
///  the gate's btrfs controls only run for real when the fixture root is the machine's btrfs filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(fixtureRootArguments()).toContain('--volume');
/// expect(fixtureRootArguments()).not.toContain('--tmpfs');
/// ```
#[test]
fn gate_suite_container_gets_the_machines_btrfs_fixture_folder() {
    // `arguments` is the ordered podman option list for the suite's fixture root.
    let arguments: Vec<String> = fixture_root_arguments();
    assert_eq!(arguments.first().map(String::as_str), Some("--volume"));
    assert!(arguments.iter().any(|argument| {
        return argument
            == &format!(
                "{RENTED_BTRFS_ROOT}:/work/package/git-policy/cli/target/gate-fixtures:rw"
            );
    }));
    assert!(!arguments.contains(&String::from("--tmpfs")));
    assert!(arguments.contains(&String::from(
        "CLI_GIT_TEST_ROOT=/work/package/git-policy/cli/target/gate-fixtures"
    )));
    assert!(arguments.contains(&String::from(
        "CLI_GIT_REAL_BTRFS_ROOT=/work/package/git-policy/cli/target/gate-fixtures"
    )));
}
