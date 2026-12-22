//! Sidecar tests for the host shared log helper error branches.

use super::{
    discard_shared_log,
    last_line_with_text,
    pull_shared_log,
    shared_file,
};
use std::fs;
use std::path::PathBuf;

fn temp_folder() -> tempfile::TempDir {
    let parent: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("target folder exists");
    return tempfile::tempdir_in(parent.as_path()).expect("temp folder");
}

#[test]
fn last_line_replaces_invalid_utf8_as_node_decodes_it() {
    let scratch: tempfile::TempDir = temp_folder();
    let path: PathBuf = scratch.path().join("invalid.log");
    fs::write(path.as_path(), b"bad\xff\n").expect("invalid text file");
    assert_eq!(
        last_line_with_text(path.to_string_lossy().as_ref()),
        "bad\u{FFFD}"
    );
}

#[test]
fn pull_shared_log_reports_a_write_error_when_the_log_folder_is_missing() {
    let scratch: tempfile::TempDir = temp_folder();
    let home: PathBuf = scratch.path().join("home");
    let missing_log_folder: PathBuf = scratch.path().join("missing-logs");
    let refused = pull_shared_log(
        home.to_string_lossy().as_ref(),
        "guest-a",
        "arm.log",
        missing_log_folder.to_string_lossy().as_ref(),
    )
    .expect_err("missing log folder refuses");
    assert_eq!(refused.name(), "Error");
    assert!(!refused.message().is_empty());
}

#[test]
fn discard_shared_log_reports_a_directory_in_place_of_the_log() {
    let scratch: tempfile::TempDir = temp_folder();
    let home: PathBuf = scratch.path().join("home");
    let guest: &str = "guest-a";
    let file_name: &str = "arm.log";
    let path: PathBuf = PathBuf::from(shared_file(
        home.to_string_lossy().as_ref(),
        guest,
        file_name,
    ));
    fs::create_dir_all(path.as_path()).expect("directory in log place");
    let refused = discard_shared_log(
        home.to_string_lossy().as_ref(),
        guest,
        file_name,
    )
    .expect_err("directory refuses");
    assert_eq!(refused.name(), "Error");
    assert!(path.is_dir());
}
