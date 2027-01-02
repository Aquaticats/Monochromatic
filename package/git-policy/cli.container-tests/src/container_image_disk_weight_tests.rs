//! Sidecar tests for the disk-weight switch and control-group support probes.

use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::*;
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::*;
use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

fn build_directory() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("crate target directory can be created");
    return parent;
}

fn write_control_group_file(
    path: &Path,
    text: &str,
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("control-group directory is created");
    }
    fs::write(path, text).expect("control-group file is written");
}

fn switch_off_environment() -> BTreeMap<String, String> {
    return BTreeMap::from([(
        String::from(DISK_WEIGHT_SWITCH),
        String::from(DISK_WEIGHT_OFF),
    )]);
}

#[test]
fn switch_off_returns_no_weight_arguments() {
    let environment: BTreeMap<String, String> = switch_off_environment();
    let missing_root: PathBuf = build_directory().join("missing-cgroup-root-switch-off");
    let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
        environment: Some(&environment),
        control_group_root: Some(&missing_root),
        user_id: Some(1000),
        rootful: None,
        stderr: None,
    };
    assert_eq!(disk_weight_arguments(&mut options), Vec::<String>::new());
}

#[test]
fn missing_root_keeps_the_weight_arguments() {
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let missing_root: PathBuf = build_directory().join("missing-cgroup-root");
    assert_eq!(
        disk_weight_support_of(&missing_root, Some(1000), None),
        DiskWeightSupport::Unclear
    );
    let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
        environment: Some(&environment),
        control_group_root: Some(&missing_root),
        user_id: Some(1000),
        rootful: None,
        stderr: None,
    };
    let arguments: Vec<String> = disk_weight_arguments(&mut options);
    assert_eq!(
        arguments,
        vec![
            format!("--blkio-weight={LOWEST_DISK_WEIGHT}"),
            format!("--cgroup-conf=io.weight={LOWEST_DISK_WEIGHT}"),
        ]
    );
}

#[test]
fn a_v1_hierarchy_is_absent_and_writes_the_note() {
    let parent: PathBuf = build_directory();
    let scratch = tempfile::tempdir_in(&parent).expect("test scratch directory is created");
    let root: PathBuf = scratch.path().join("cgroup");
    fs::create_dir_all(root.join("blkio")).expect("v1 blkio directory is created");
    assert_eq!(
        disk_weight_support_of(&root, Some(1000), Some(false)),
        DiskWeightSupport::Absent
    );
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let mut sink: Vec<u8> = Vec::new();
    let arguments: Vec<String>;
    {
        let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
            environment: Some(&environment),
            control_group_root: Some(&root),
            user_id: Some(1000),
            rootful: Some(false),
            stderr: Some(&mut sink),
        };
        arguments = disk_weight_arguments(&mut options);
    }
    assert_eq!(arguments, Vec::<String>::new());
    assert_eq!(
        String::from_utf8(sink).expect("note is UTF-8"),
        format!("{DISK_WEIGHT_UNAVAILABLE_NOTE}\n")
    );
}

#[test]
fn a_rootful_v2_hierarchy_with_io_weight_is_available() {
    let parent: PathBuf = build_directory();
    let scratch = tempfile::tempdir_in(&parent).expect("test scratch directory is created");
    let root: PathBuf = scratch.path().join("cgroup");
    write_control_group_file(&root.join("cgroup.controllers"), "cpu memory io\n");
    write_control_group_file(&root.join("io.cost.model"), "model\n");
    write_control_group_file(
        &root.join("machine.slice").join("cgroup.controllers"),
        "cpu io\n",
    );
    write_control_group_file(&root.join("machine.slice").join("io.weight"), "100\n");
    assert_eq!(
        disk_weight_support_of(&root, None, Some(true)),
        DiskWeightSupport::Available
    );
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let mut sink: Vec<u8> = Vec::new();
    let arguments: Vec<String>;
    {
        let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
            environment: Some(&environment),
            control_group_root: Some(&root),
            user_id: None,
            rootful: Some(true),
            stderr: Some(&mut sink),
        };
        arguments = disk_weight_arguments(&mut options);
    }
    assert_eq!(
        arguments,
        vec![
            format!("--blkio-weight={LOWEST_DISK_WEIGHT}"),
            format!("--cgroup-conf=io.weight={LOWEST_DISK_WEIGHT}"),
        ]
    );
    assert!(sink.is_empty(), "no absence note is written when available");
}

#[test]
fn a_root_without_the_io_controller_is_absent() {
    let parent: PathBuf = build_directory();
    let scratch = tempfile::tempdir_in(&parent).expect("test scratch directory is created");
    let root: PathBuf = scratch.path().join("cgroup");
    write_control_group_file(&root.join("cgroup.controllers"), "cpu memory\n");
    assert_eq!(
        disk_weight_support_of(&root, Some(1000), Some(true)),
        DiskWeightSupport::Absent
    );
}

#[test]
fn a_rootless_v2_hierarchy_with_delegated_io_is_available() {
    let parent: PathBuf = build_directory();
    let scratch = tempfile::tempdir_in(&parent).expect("test scratch directory is created");
    let root: PathBuf = scratch.path().join("cgroup");
    write_control_group_file(&root.join("cgroup.controllers"), "cpu memory io\n");
    write_control_group_file(&root.join("io.cost.model"), "model\n");
    let manager: PathBuf = root
        .join("user.slice")
        .join("user-1000.slice")
        .join("user@1000.service");
    write_control_group_file(&manager.join("cgroup.controllers"), "cpu io\n");
    write_control_group_file(&manager.join("io.weight"), "100\n");
    write_control_group_file(&manager.join("cgroup.subtree_control"), "cpu io\n");
    assert_eq!(
        disk_weight_support_of(&root, Some(1000), Some(false)),
        DiskWeightSupport::Available
    );
}

#[test]
fn this_machines_control_groups_say_what_disk_weight_they_take() {
    let support: DiskWeightSupport = disk_weight_support_of(Path::new(CGROUP_ROOT), None, None);
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let mut sink: Vec<u8> = Vec::new();
    let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
        environment: Some(&environment),
        control_group_root: None,
        user_id: None,
        rootful: None,
        stderr: Some(&mut sink),
    };
    let arguments: Vec<String> = disk_weight_arguments(&mut options);
    let both: Vec<String> = vec![
        format!("--blkio-weight={LOWEST_DISK_WEIGHT}"),
        format!("--cgroup-conf=io.weight={LOWEST_DISK_WEIGHT}"),
    ];
    println!(
        "this machine's control groups answer {support} and its disk-weight arguments are {arguments:?}"
    );
    if support == DiskWeightSupport::Absent {
        assert_eq!(arguments, Vec::<String>::new());
    } else {
        assert_eq!(arguments, both);
    }
}
