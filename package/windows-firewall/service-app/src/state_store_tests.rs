//! Controls for the one versioned state file and its refusals.

/// What:
///     `super::*` brings the state-file readers and writers of `state_store.rs` into this
///     test file,
///     private names included:
///     `read_service_state`,
///     `write_service_state`,
///     `parse_state`,
///     `StateStoreError` and the temporary-file helpers.
/// Why:
///     The controls write and read real state files in a test folder
///     and check the error each unreadable or unknown-version file gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as stateStore from './state_store.ts';
/// ```
use super::*;
/// What:
///     `std::fs` reads and clears the test folders.
/// Why:
///     The tests exercise the real file read and write path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `crate::{ Action, Expiry, Rule, Target, WindowsPath }` build one stored answer.
/// Why:
///     The round-trip test stores an answer so it is not only empty state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Rule, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    Rule,
    Target,
    WindowsPath,
};

/// Makes an empty folder beside the test program,
/// never in the system temporary folder.
fn test_folder(name: &str) -> PathBuf {
    let program: PathBuf = std::env::current_exe().expect("the test program has a path");
    let parent: &Path = program.parent().expect("a program is inside a folder");
    let folder: PathBuf = parent
        .join("test-files")
        .join("service-app-store")
        .join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).expect("the old test folder is removed");
    }
    fs::create_dir_all(&folder).expect("the test folder is made");
    return folder;
}

/// State with an answer and undo round-trips and writes a final newline.
#[test]
fn state_round_trips_through_versioned_json() {
    let folder: PathBuf = test_folder("round-trip");
    let path: PathBuf = folder.join("service-state.json");
    let mut data: ServiceData = ServiceData::new();
    let rule: Rule = Rule::new(
        "answer-1",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Program Files\Adobe"),
        },
        Expiry::Forever,
    );
    data.rules.push(rule);
    write_service_state(&path, &data).expect("the state is written");
    let text: String = fs::read_to_string(&path).expect("the state is readable");
    assert!(text.contains("\"version\": 3"));
    assert!(text.contains("\"answer-1\""));
    assert!(text.ends_with('\n'));
    let read_back: ServiceData = read_service_state(&path).expect("the state is read");
    assert_eq!(read_back, data);
}

/// A newer state file is refused and left unchanged.
#[test]
fn newer_version_is_refused_and_not_overwritten() {
    let folder: PathBuf = test_folder("newer");
    let path: PathBuf = folder.join("service-state.json");
    fs::write(&path, "{\"version\":99}\n").expect("the newer state is written");
    let error: StateStoreError = read_service_state(&path).expect_err("a newer file is refused");
    assert!(matches!(
        error,
        StateStoreError::NewerVersion {
            found: 99,
            supported: 3
        }
    ));
    let data: ServiceData = ServiceData::new();
    let write_error: StateStoreError =
        write_service_state(&path, &data).expect_err("a newer file is not overwritten");
    assert!(matches!(
        write_error,
        StateStoreError::UnreadableExisting { .. }
    ));
    assert_eq!(
        fs::read_to_string(&path).expect("the file is still readable"),
        "{\"version\":99}\n"
    );
}

/// Broken JSON is refused with its parser message.
#[test]
fn invalid_json_is_refused() {
    let folder: PathBuf = test_folder("invalid");
    let path: PathBuf = folder.join("service-state.json");
    fs::write(&path, "{not json").expect("the broken state is written");
    let error: StateStoreError = read_service_state(&path).expect_err("broken JSON is refused");
    assert!(matches!(error, StateStoreError::InvalidJson(_)));
    assert!(error.to_string().contains("JSON"));
}

/// A missing file is reported as an I/O failure with its path.
#[test]
fn missing_file_is_an_io_failure() {
    let folder: PathBuf = test_folder("missing");
    let path: PathBuf = folder.join("absent.json");
    let error: StateStoreError = read_service_state(&path).expect_err("a missing file is an error");
    assert!(matches!(error, StateStoreError::Io { .. }));
    assert!(error.to_string().contains("cannot use the state file"));
}

/// Writing a state with another version is refused before touching the file.
#[test]
fn writing_another_version_is_refused() {
    let folder: PathBuf = test_folder("version-write");
    let path: PathBuf = folder.join("service-state.json");
    let mut data: ServiceData = ServiceData::new();
    data.version = 99;
    let error: StateStoreError =
        write_service_state(&path, &data).expect_err("another version is refused");
    assert!(matches!(
        error,
        StateStoreError::NewerVersion {
            found: 99,
            supported: 3
        }
    ));
    assert!(!path.exists());
}

/// A file without a version field is refused as invalid state.
#[test]
fn missing_version_field_is_refused() {
    let folder: PathBuf = test_folder("no-version");
    let path: PathBuf = folder.join("service-state.json");
    fs::write(&path, "{}").expect("the versionless state is written");
    let error: StateStoreError =
        read_service_state(&path).expect_err("a file without a version is refused");
    assert!(matches!(error, StateStoreError::InvalidJson(_)));
}
