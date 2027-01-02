//! Container bounds,
//! identity and image helper tests of the gate program.

use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::DiskWeightOptions;

/// Import the shared gate image tag reader.
use git_policy_cli_container_tests::gate_manifest_image_tag::gate_image_tag_of_value as gate_image_tag_of;
use git_policy_cli_container_tests::remote_prepare_machine_constants::RENTED_BTRFS_ROOT;
use git_policy_cli_container_tests::remote_verdict_program_bounds::{
    clippy_toolchain_arguments,
    container_bounds_for_cpus,
    container_bounds_of,
    fixture_root_arguments,
    gate_container_arguments_of,
    rented_machine_processor_count,
};
use git_policy_cli_container_tests::remote_verdict_program_operations::{
    ProgramContainerBounds,
    SyscallProfile,
};
use git_policy_cli_container_tests::remote_verdict_script_constants::GATE_SNAPSHOT_ARCHIVE;

use crate::remote_verdict_support::scratch_dir;

/// Write one file of a made-up control-group hierarchy.
fn write_control_group_file(
    path: &Path,
    text: &str,
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("control-group directory is created");
    }
    fs::write(path, text).expect("control-group file is written");
}

/// Build a made-up rootful hierarchy with or without the disk controller.
fn cgroup_root(
    scratch: &Path,
    with_io_controller: bool,
) -> PathBuf {
    let root: PathBuf = scratch.join(if with_io_controller {
        "with-io-controller"
    } else {
        "without-io-controller"
    });
    let controllers: &str = if with_io_controller {
        "cpu io\n"
    } else {
        "cpu memory\n"
    };
    write_control_group_file(root.join("cgroup.controllers").as_path(), controllers);
    if with_io_controller {
        write_control_group_file(root.join("cgroup.subtree_control").as_path(), "cpu io\n");
        write_control_group_file(root.join("io.cost.model").as_path(), "");
        write_control_group_file(
            root.join("machine.slice")
                .join("cgroup.controllers")
                .as_path(),
            "cpu io\n",
        );
        write_control_group_file(
            root.join("machine.slice").join("io.weight").as_path(),
            "default 100\n",
        );
    }
    return root;
}

/// Build the disk-weight options a made-up control-group hierarchy answers.
fn disk_weight_options<'options>(
    environment: &'options BTreeMap<String, String>,
    root: &'options Path,
    sink: &'options mut Vec<u8>,
) -> DiskWeightOptions<'options> {
    return DiskWeightOptions {
        environment: Some(environment),
        control_group_root: Some(root),
        user_id: Some(1000),
        rootful: Some(true),
        stderr: Some(sink),
    };
}

/// The shared arguments every gate container carries.
fn shared_arguments() -> Vec<String> {
    return vec![
        String::from("--rm"),
        String::from("--init"),
        String::from("--network=none"),
        String::from("--security-opt"),
        String::from("apparmor=unconfined"),
        String::from("--env"),
        String::from("CLI_GIT_STATMOUNT_ALLOWED_IN_CONTAINERS=1"),
    ];
}

/// The two disk-weight words.
fn disk_weight_words() -> Vec<String> {
    return vec![
        String::from("--blkio-weight=10"),
        String::from("--cgroup-conf=io.weight=10"),
    ];
}

#[test]
fn container_bounds_follow_shared_limits_and_filter_disk_weight() {
    let scratch = scratch_dir("program-bounds");
    let profile = SyscallProfile {
        arguments: vec![
            String::from("--env"),
            String::from("CLI_GIT_STATMOUNT_ALLOWED_IN_CONTAINERS=1"),
        ],
        lines: Vec::new(),
    };
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let shared: Vec<String> = shared_arguments();
    let mut base_suite: Vec<String> = shared.clone();
    base_suite.extend([
        String::from("--memory=4g"),
        String::from("--cpus=4"),
        String::from("--pids-limit=1024"),
    ]);
    let mut base_clippy: Vec<String> = shared.clone();
    base_clippy.extend([
        String::from("--memory=8g"),
        String::from("--cpus=4"),
        String::from("--pids-limit=1024"),
    ]);
    for with_io_controller in [true, false] {
        let root: PathBuf = cgroup_root(scratch.path(), with_io_controller);
        let mut sink: Vec<u8> = Vec::new();
        let mut options = disk_weight_options(&environment, root.as_path(), &mut sink);
        let mut expected_suite: Vec<String> = base_suite.clone();
        let mut expected_clippy: Vec<String> = base_clippy.clone();
        if with_io_controller {
            expected_suite.extend(disk_weight_words());
            expected_clippy.extend(disk_weight_words());
        }
        let complete: ProgramContainerBounds =
            container_bounds_for_cpus(4, true, &profile, &mut options);
        assert_eq!(complete.suite, expected_suite);
        assert_eq!(complete.clippy, expected_clippy);
        let filtered: ProgramContainerBounds =
            container_bounds_for_cpus(4, false, &profile, &mut options);
        assert_eq!(filtered.suite, base_suite);
        assert_eq!(filtered.clippy, base_clippy);
    }
}

#[test]
fn eight_processors_grow_the_rented_gate_containers_and_suite_memory() {
    let scratch = scratch_dir("program-bounds-eight");
    let profile = SyscallProfile {
        arguments: vec![
            String::from("--env"),
            String::from("CLI_GIT_STATMOUNT_ALLOWED_IN_CONTAINERS=1"),
        ],
        lines: Vec::new(),
    };
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let shared: Vec<String> = shared_arguments();
    let mut base_suite: Vec<String> = shared.clone();
    base_suite.extend([
        String::from("--memory=8g"),
        String::from("--cpus=8"),
        String::from("--pids-limit=2048"),
    ]);
    let mut base_clippy: Vec<String> = shared.clone();
    base_clippy.extend([
        String::from("--memory=8g"),
        String::from("--cpus=8"),
        String::from("--pids-limit=2048"),
    ]);
    for with_io_controller in [true, false] {
        let root: PathBuf = cgroup_root(scratch.path(), with_io_controller);
        for include_disk_weight in [true, false] {
            let mut sink: Vec<u8> = Vec::new();
            let mut options = disk_weight_options(&environment, root.as_path(), &mut sink);
            let mut expected_suite: Vec<String> = base_suite.clone();
            let mut expected_clippy: Vec<String> = base_clippy.clone();
            if with_io_controller && include_disk_weight {
                expected_suite.extend(disk_weight_words());
                expected_clippy.extend(disk_weight_words());
            }
            let complete: ProgramContainerBounds =
                container_bounds_for_cpus(8, include_disk_weight, &profile, &mut options);
            assert_eq!(complete.suite, expected_suite);
            assert_eq!(complete.clippy, expected_clippy);
        }
    }
}

#[test]
fn the_gate_program_bounds_read_this_machines_processor_count() {
    let scratch = scratch_dir("program-bounds-this-machine");
    let missing_root: PathBuf = scratch.path().join("missing-cgroup-root");
    let profile = SyscallProfile {
        arguments: Vec::new(),
        lines: Vec::new(),
    };
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let mut sink: Vec<u8> = Vec::new();
    let mut options = disk_weight_options(&environment, missing_root.as_path(), &mut sink);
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
            format!("{RENTED_BTRFS_ROOT}:/work/package/gate-fixtures:rw"),
            String::from("--env"),
            String::from("CLI_GIT_TEST_ROOT=/work/package/gate-fixtures"),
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
        return argument == &format!("{RENTED_BTRFS_ROOT}:/work/package/gate-fixtures:rw");
    }));
    assert!(!arguments.contains(&String::from("--tmpfs")));
    assert!(arguments.contains(&String::from(
        "CLI_GIT_TEST_ROOT=/work/package/gate-fixtures"
    )));
}
