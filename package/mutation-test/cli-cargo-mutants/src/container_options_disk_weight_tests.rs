//! What:
//!  Unit controls for the disk-weight support dispatch and Weight argument builder.
//! Why:
//!  The switch,
//!  hierarchy result and absence note decide whether started containers carry the weight.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(diskWeightArguments({ environment, controlGroupRoot, rootful })).toEqual([...]);
//! ```

/// Import the parent entry points and records.
use super::{
    DiskWeightOptions,
    DiskWeightSupport,
    disk_weight_arguments,
    disk_weight_arguments_for_process,
    disk_weight_support_of,
};
/// Import the switch constants.
use crate::container_options_constants::{
    DISK_WEIGHT_OFF,
    DISK_WEIGHT_SWITCH,
    LOWEST_DISK_WEIGHT,
};
/// Import ordered maps for injected environments.
use std::collections::BTreeMap;
/// Import filesystem helpers for disposable cgroup trees.
use std::fs;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the disposable directory holder.
use tempfile::TempDir;

/// Creates a disposable directory under the package build directory.
fn disposable_tree() -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-fixtures");
    std::fs::create_dir_all(base.as_path()).expect("fixture base directory");
    return tempfile::Builder::new()
        .prefix("container-options-")
        .tempdir_in(base.as_path())
        .expect("disposable fixture directory");
}

/// Writes a relative file inside a disposable tree.
fn write_tree_file(
    root: &Path,
    relative: &str,
    content: &str,
) {
    let destination: PathBuf = root.join(relative);
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent).expect("parent directory");
    }
    fs::write(destination.as_path(), content.as_bytes()).expect("fixture file write");
}

/// Builds an environment map with one switch value.
fn environment_of(value: &str) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::<String, String>::new();
    environment.insert(DISK_WEIGHT_SWITCH.to_string(), value.to_string());
    return environment;
}

/// Creates a rootful available hierarchy tree.
fn available_root() -> TempDir {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    write_tree_file(root, "cgroup.controllers", "cpu io\n");
    write_tree_file(root, "cgroup.subtree_control", "cpu io\n");
    write_tree_file(root, "io.cost.model", "");
    write_tree_file(root, "machine.slice/cgroup.controllers", "cpu io\n");
    write_tree_file(root, "machine.slice/io.weight", "default 100\n");
    return temp;
}

/// Creates a rootful hierarchy whose kernel exposes no io.weight.
fn absent_root() -> TempDir {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    write_tree_file(root, "cgroup.controllers", "cpu io\n");
    write_tree_file(root, "cgroup.subtree_control", "cpu io\n");
    write_tree_file(root, "workload.slice/cgroup.controllers", "cpu io\n");
    return temp;
}

/// Both weight options use the lowest disk weight.
#[test]
fn builds_both_weight_arguments_from_lowest_weight() {
    let temp: TempDir = available_root();
    let empty: BTreeMap<String, String> = BTreeMap::<String, String>::new();
    let mut sink: Vec<u8> = Vec::<u8>::new();
    let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
        environment: Some(&empty),
        control_group_root: Some(temp.path()),
        user_id: None,
        rootful: Some(true),
        stderr: Some(&mut sink),
    };
    assert_eq!(
        disk_weight_arguments(&mut options),
        vec![
            format!("--blkio-weight={LOWEST_DISK_WEIGHT}"),
            format!("--cgroup-conf=io.weight={LOWEST_DISK_WEIGHT}"),
        ]
    );
    assert!(sink.is_empty());
}

/// An absent hierarchy drops the options and writes the note once.
#[test]
fn drops_weight_and_writes_note_when_absent() {
    let temp: TempDir = absent_root();
    let empty: BTreeMap<String, String> = BTreeMap::<String, String>::new();
    let mut sink: Vec<u8> = Vec::<u8>::new();
    let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
        environment: Some(&empty),
        control_group_root: Some(temp.path()),
        user_id: None,
        rootful: Some(true),
        stderr: Some(&mut sink),
    };
    assert!(disk_weight_arguments(&mut options).is_empty());
    let note: String = String::from_utf8(sink).expect("note is UTF-8");
    assert_eq!(note.matches('\n').count(), 1);
    assert!(note.contains("io.weight"));
}

/// Only the exact switch value off drops the options silently.
#[test]
fn respects_the_disk_weight_switch() {
    let temp: TempDir = absent_root();
    let off: BTreeMap<String, String> = environment_of(DISK_WEIGHT_OFF);
    let mut sink: Vec<u8> = Vec::<u8>::new();
    let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
        environment: Some(&off),
        control_group_root: Some(temp.path()),
        user_id: None,
        rootful: Some(true),
        stderr: Some(&mut sink),
    };
    assert!(disk_weight_arguments(&mut options).is_empty());
    assert!(sink.is_empty());
    let available: TempDir = available_root();
    let both: Vec<String> = vec![
        format!("--blkio-weight={LOWEST_DISK_WEIGHT}"),
        format!("--cgroup-conf=io.weight={LOWEST_DISK_WEIGHT}"),
    ];
    for value in ["", "on", "OFF", "0"] {
        let environment: BTreeMap<String, String> = environment_of(value);
        let mut available_options: DiskWeightOptions<'_> = DiskWeightOptions {
            environment: Some(&environment),
            control_group_root: Some(available.path()),
            user_id: None,
            rootful: Some(true),
            stderr: None,
        };
        assert_eq!(disk_weight_arguments(&mut available_options), both);
    }
}

/// The support dispatch derives rootful from account zero and honors explicit rootful.
#[test]
fn dispatches_support_by_account_and_rootful_flag() {
    let available: TempDir = available_root();
    assert_eq!(
        disk_weight_support_of(available.path(), Some(0), None),
        DiskWeightSupport::Available
    );
    assert_eq!(
        disk_weight_support_of(available.path(), Some(1000), Some(true)),
        DiskWeightSupport::Available
    );
    assert_eq!(
        disk_weight_support_of(available.path(), Some(1000), None),
        DiskWeightSupport::Unclear
    );
}

/// Process-default weight arguments return a vector without a sink error.
#[test]
fn derives_process_weight_arguments_without_panicking() {
    let built: Vec<String> = disk_weight_arguments_for_process();
    assert!(built.len() <= 2);
}
