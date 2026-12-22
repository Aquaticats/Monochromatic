//! What:
//!  Unit controls for the read-only cgroup file probes.
//! Why:
//!  Path kinds,
//!  controller words and kernel io.weight detection decide the disk-weight support answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(kernelExposesIoWeight({ root })).toBe('available');
//! ```

/// Import the parent file probes.
use super::{
    controllers_at,
    kernel_exposes_io_weight,
    list_includes_io,
    path_kind_of,
};
/// Import the typed probe results.
use crate::container_options_disk_weight_types::{
    ControllerList,
    DiskWeightSupport,
    PathKind,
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

/// Classifies regular files,
///  directories,
///  missing paths and unreadable paths.
#[test]
fn classifies_files_directories_and_missing_paths() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    write_tree_file(root, "file", "text");
    fs::create_dir_all(root.join("directory")).expect("directory");
    assert_eq!(path_kind_of(&root.join("file")), PathKind::File);
    assert_eq!(path_kind_of(&root.join("directory")), PathKind::Directory);
    assert_eq!(path_kind_of(&root.join("missing")), PathKind::Missing);
    assert_eq!(path_kind_of(&root.join("file/child")), PathKind::Missing);
}

/// Controller words split on spaces,
///  newlines and tabs and ignore empty fields.
#[test]
fn reads_controller_words_and_missing_files() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    write_tree_file(root, "cgroup.controllers", "cpuset cpu\tio\n memory pids\n");
    let list: ControllerList = controllers_at(&root.join("cgroup.controllers"));
    assert_eq!(list_includes_io(list), Some(true));
    let missing: ControllerList = controllers_at(&root.join("absent"));
    assert!(matches!(missing, ControllerList::Missing));
    assert_eq!(list_includes_io(missing), None);
    write_tree_file(root, "empty", "");
    let empty: ControllerList = controllers_at(&root.join("empty"));
    assert_eq!(list_includes_io(empty), Some(false));
}

/// The root iocost model file proves the kernel exposes io.weight.
#[test]
fn detects_kernel_weight_from_cost_model_file() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    write_tree_file(root, "io.cost.model", "");
    assert_eq!(kernel_exposes_io_weight(root), DiskWeightSupport::Available);
}

/// A child with the io controller but no weight file proves absence.
#[test]
fn detects_absent_kernel_weight_from_io_child() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    write_tree_file(root, "workload.slice/cgroup.controllers", "cpu io\n");
    assert_eq!(kernel_exposes_io_weight(root), DiskWeightSupport::Absent);
    write_tree_file(root, "workload.slice/io.weight", "default 100\n");
    assert_eq!(kernel_exposes_io_weight(root), DiskWeightSupport::Available);
}

/// A root without cost model or io child is unclear.
#[test]
fn leaves_unrecognised_kernel_layout_unclear() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    write_tree_file(root, "workload.slice/cgroup.controllers", "cpu memory\n");
    assert_eq!(kernel_exposes_io_weight(root), DiskWeightSupport::Unclear);
}
