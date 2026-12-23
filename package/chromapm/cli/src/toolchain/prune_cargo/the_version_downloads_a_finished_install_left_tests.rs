//! What:
//! The controls of the removal of downloaded archives under `<toolchain root>/downloads/<tool>/<version>/`.
//! Why:
//! An unpacked archive goes beside processes that show no evidence of using it,
//! while a file an install is still writing (ending `.download`) or a readable process record naming it keeps its
//! directory,
//! and a dry run names the directory and leaves it.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use super::super::a_scan_a_control_named;
use super::super::a_scan_that_holds_nothing;
use super::prune_version_downloads;

fn a_download_directory(root: &Path) -> PathBuf {
    let directory: PathBuf = root.join("downloads").join("goserve").join("1.0.0");
    fs::create_dir_all(&directory).expect("make the version download directory");
    fs::write(directory.join("goserve.tar.gz"), b"archive bytes\n").expect("write the archive");
    return directory;
}

#[test]
fn a_finished_version_download_directory_goes() {
    let root: tempfile::TempDir = crate::test_scratch::scratch();
    let directory: PathBuf = a_download_directory(root.path());
    let running = a_scan_that_holds_nothing();
    let mut removed: Vec<PathBuf> = Vec::new();
    prune_version_downloads(root.path(), false, &mut removed, &running).expect("the removal runs");
    assert_eq!(removed, vec![directory.clone()]);
    assert!(!directory.exists());
}

#[test]
fn a_dry_run_names_the_version_download_directory_and_leaves_it() {
    let root: tempfile::TempDir = crate::test_scratch::scratch();
    let directory: PathBuf = a_download_directory(root.path());
    let running = a_scan_that_holds_nothing();
    let mut removed: Vec<PathBuf> = Vec::new();
    prune_version_downloads(root.path(), true, &mut removed, &running).expect("the dry run runs");
    assert_eq!(removed, vec![directory.clone()]);
    assert!(directory.join("goserve.tar.gz").is_file());
}

#[test]
fn a_version_download_directory_holding_a_file_an_install_is_writing_stays() {
    let root: tempfile::TempDir = crate::test_scratch::scratch();
    let directory: PathBuf = a_download_directory(root.path());
    fs::write(directory.join("goserve.tar.gz.download"), b"partial\n")
        .expect("write the half-written download");
    let running = a_scan_that_holds_nothing();
    let mut removed: Vec<PathBuf> = Vec::new();
    prune_version_downloads(root.path(), false, &mut removed, &running).expect("the removal runs");
    assert!(removed.is_empty(), "{removed:?}");
    assert!(directory.is_dir());
    assert!(directory.join("goserve.tar.gz.download").is_file());
}

#[test]
fn a_hidden_or_plain_name_that_is_no_version_stays() {
    let root: tempfile::TempDir = crate::test_scratch::scratch();
    let hidden: PathBuf = root
        .path()
        .join("downloads")
        .join("goserve")
        .join(".hidden");
    fs::create_dir_all(&hidden).expect("make the hidden directory");
    fs::write(hidden.join("archive"), b"archive bytes\n").expect("write the archive");
    let running = a_scan_that_holds_nothing();
    let mut removed: Vec<PathBuf> = Vec::new();
    prune_version_downloads(root.path(), false, &mut removed, &running).expect("the removal runs");
    assert!(removed.is_empty(), "{removed:?}");
    assert!(hidden.is_dir());
}

#[test]
fn a_version_download_directory_a_process_names_stays() {
    let root: tempfile::TempDir = crate::test_scratch::scratch();
    let directory: PathBuf = a_download_directory(root.path());
    let archive: PathBuf = directory.join("goserve.tar.gz");
    let running = a_scan_a_control_named(vec![archive], Vec::new());
    let mut removed: Vec<PathBuf> = Vec::new();
    prune_version_downloads(root.path(), false, &mut removed, &running).expect("the removal runs");
    assert!(removed.is_empty(), "{removed:?}");
    assert!(directory.join("goserve.tar.gz").is_file());
}
