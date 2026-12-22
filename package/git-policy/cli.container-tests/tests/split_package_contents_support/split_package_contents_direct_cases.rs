//! What:
//!  Direct Rust controls for split package contents branches the corpus records.
//! Why:
//!  Public exports,
//!  optional JSON fields and the typed read refusal stay checked beside the corpus.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Direct assertions on the exported package contents surface.
//! ```

use crate::support;
use git_policy_cli_container_tests::split_package_contents::{
    BUILD_FILE,
    ProgramPackages,
    README_FILE,
    SplitPlacementInputsError,
    package_source_count_of,
    program_packages_in,
};
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

/// The exported page and task file names match the TypeScript constants.
#[test]
fn split_package_contents_constants_name_page_and_task_file() {
    assert_eq!(README_FILE, "README.md");
    assert_eq!(BUILD_FILE, "BUILD");
}

/// A manifest without a package name serializes only the empty package list.
#[test]
fn split_package_contents_program_packages_without_name_omits_optional_fields() {
    let folded: Vec<String> = vec!["safe-file-saving".to_string()];
    let answer: ProgramPackages = program_packages_in("[package]\n", folded.as_slice());
    assert_eq!(answer.program_package, None);
    assert_eq!(answer.program_crate_path, None);
    assert!(answer.program_packages.is_empty());
    let encoded: Value = serde_json::to_value(&answer).expect("answer serializes");
    let members = encoded.as_object().expect("answer is an object");
    assert!(!members.contains_key("programPackage"));
    assert!(!members.contains_key("programCratePath"));
    assert_eq!(
        members.get("programPackages"),
        Some(&Value::Array(Vec::new()))
    );
}

/// An unreadable package folder keeps its path and permission I/O kind.
#[test]
fn split_package_contents_source_count_unreadable_folder_keeps_path_and_kind() {
    let temp = tempfile::Builder::new()
        .prefix("split-package-contents-direct-")
        .tempdir_in(support::scratch_parent())
        .expect("disposable fixture folder is created");
    let folder: PathBuf = temp.path().join("package/safe-file-saving/core-rust");
    fs::create_dir_all(folder.as_path()).expect("package folder is created");
    fs::set_permissions(folder.as_path(), fs::Permissions::from_mode(0o000))
        .expect("fixture folder mode is set");
    let outcome = package_source_count_of(temp.path(), "safe-file-saving");
    fs::set_permissions(folder.as_path(), fs::Permissions::from_mode(0o755))
        .expect("fixture folder mode is restored");
    match outcome {
        Err(SplitPlacementInputsError::Read {
            path,
            kind,
            ..
        }) => {
            assert_eq!(path, folder);
            assert_eq!(kind, std::io::ErrorKind::PermissionDenied);
        }
        other => panic!("expected a read refusal, got {other:?}"),
    }
}
