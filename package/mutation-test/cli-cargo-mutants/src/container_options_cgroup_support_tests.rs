//! What:
//!  Unit controls for rootful and rootless cgroup hierarchy support checks.
//! Why:
//!  Version detection and the rootful and rootless paths decide when io.weight is available or absent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(rootfulSupportOf({ root })).toBe('available');
//! ```

/// Import the parent hierarchy checks.
use super::{
    hierarchy_version_of,
    rootful_support_of,
    rootless_support_of,
};
/// Import the hierarchy and support result types.
use crate::container_options_disk_weight_types::{
    DiskWeightSupport,
    HierarchyVersion,
};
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

/// The hierarchy version follows controller files and v1 mount directories.
#[test]
fn classifies_cgroup_hierarchy_versions() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    assert_eq!(hierarchy_version_of(root), HierarchyVersion::Unclear);
    write_tree_file(root, "blkio/blkio.weight", "100\n");
    assert_eq!(hierarchy_version_of(root), HierarchyVersion::V1);
    write_tree_file(root, "cgroup.controllers", "cpuset cpu io\n");
    assert_eq!(hierarchy_version_of(root), HierarchyVersion::V2);
}

/// A rootful v2 hierarchy with io.cost.model and a machine slice weight file is available.
#[test]
fn checks_rootful_machine_slice_and_libpod_parent() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    write_tree_file(root, "cgroup.controllers", "cpuset cpu io memory pids\n");
    write_tree_file(
        root,
        "cgroup.subtree_control",
        "cpuset cpu io memory pids\n",
    );
    write_tree_file(root, "io.cost.model", "");
    write_tree_file(root, "machine.slice/cgroup.controllers", "cpu io\n");
    write_tree_file(root, "machine.slice/io.weight", "default 100\n");
    assert_eq!(rootful_support_of(root), DiskWeightSupport::Available);
    let libpod_temp: TempDir = disposable_tree();
    let libpod_root: &Path = libpod_temp.path();
    write_tree_file(libpod_root, "cgroup.controllers", "cpu io\n");
    write_tree_file(libpod_root, "cgroup.subtree_control", "cpu io\n");
    write_tree_file(libpod_root, "io.cost.model", "");
    write_tree_file(libpod_root, "libpod_parent/cgroup.controllers", "cpu io\n");
    write_tree_file(libpod_root, "libpod_parent/io.weight", "default 100\n");
    assert_eq!(
        rootful_support_of(libpod_root),
        DiskWeightSupport::Available
    );
}

/// Rootful parents missing or without weight prove absence or keep the root subtree answer.
#[test]
fn checks_rootful_parent_and_subtree_fallbacks() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    write_tree_file(root, "cgroup.controllers", "cpu io\n");
    write_tree_file(root, "cgroup.subtree_control", "cpu io\n");
    write_tree_file(root, "io.cost.model", "");
    assert_eq!(rootful_support_of(root), DiskWeightSupport::Available);
    write_tree_file(root, "cgroup.subtree_control", "cpu\n");
    assert_eq!(rootful_support_of(root), DiskWeightSupport::Unclear);
    write_tree_file(root, "machine.slice/cgroup.controllers", "cpu io\n");
    assert_eq!(rootful_support_of(root), DiskWeightSupport::Absent);
}

/// A rootless manager with delegated io and a slice weight file is available.
#[test]
fn checks_rootless_manager_and_slice_paths() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    write_tree_file(root, "cgroup.controllers", "cpu io\n");
    write_tree_file(root, "io.cost.model", "");
    let manager: &str = "user.slice/user-1000.slice/user@1000.service";
    write_tree_file(root, &format!("{manager}/cgroup.controllers"), "cpu io\n");
    write_tree_file(
        root,
        &format!("{manager}/user.slice/cgroup.controllers"),
        "cpu io\n",
    );
    write_tree_file(
        root,
        &format!("{manager}/user.slice/io.weight"),
        "default 100\n",
    );
    assert_eq!(
        rootless_support_of(root, 1000),
        DiskWeightSupport::Available
    );
    let without_slice: TempDir = disposable_tree();
    let without_root: &Path = without_slice.path();
    write_tree_file(without_root, "cgroup.controllers", "cpu io\n");
    write_tree_file(without_root, "io.cost.model", "");
    write_tree_file(
        without_root,
        &format!("{manager}/cgroup.controllers"),
        "cpu memory\n",
    );
    assert_eq!(
        rootless_support_of(without_root, 1000),
        DiskWeightSupport::Absent
    );
    let missing_manager: TempDir = disposable_tree();
    let missing_root: &Path = missing_manager.path();
    write_tree_file(missing_root, "cgroup.controllers", "cpu io\n");
    write_tree_file(missing_root, "io.cost.model", "");
    assert_eq!(
        rootless_support_of(missing_root, 1000),
        DiskWeightSupport::Unclear
    );
}
