//! Controls for the one versioned JSON rules file,
//! its plain refusals and its never-overwrite rule for newer versions.

/// What:
///     `std::fs` is the standard library's filesystem functions for tests.
/// Why:
///     The file behaviour under test is the real read and write path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `std::path::{ Path, PathBuf }` are a borrowed filesystem path and an owned one.
/// Why:
///     Tests build one test folder under the build directory and join file names onto it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Everything in the file under test,
/// its private names included.
use super::*;
/// What:
///     `crate::{ Action, Expiry, Target, WindowsPath }` are the stored rule's pieces.
/// Why:
///     The tests build sample rules of every target shape for the round trip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Target, WindowsPath } from '../index.ts';
/// ```
use crate::{
    Action,
    Expiry,
    Target,
    WindowsPath,
};

/// Makes an empty folder for one test beside the test program,
/// never in the system temporary folder.
fn test_folder(name: &str) -> PathBuf {
    // `current_exe()` finds the running test binary; its parent is the build's deps folder.
    let program: PathBuf = std::env::current_exe().expect("the test program has a path");
    let parent: &Path = program.parent().expect("a program is inside a folder");
    let folder: PathBuf = parent.join("test-files").join("rule-core-store").join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).expect("the old test folder is removed");
    }
    fs::create_dir_all(&folder).expect("the test folder is made");
    return folder;
}

/// Builds one stored rule of each target shape and limit.
fn sample_rules() -> Vec<Rule> {
    let folder: Rule = Rule::new(
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Program Files\Adobe"),
            exceptions: vec![WindowsPath::new(r"C:\Program Files\Adobe\Acrobat.exe")],
        },
        Expiry::UntilRestart,
    )
    .with_port(443);
    let program: Rule = Rule::new(
        Action::Allow,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\app.exe"),
            signer: Some("Contoso".to_string()),
        },
        Expiry::At {
            unix_seconds: 1_900_000_000,
        },
    )
    .with_address("192.168.1.20");
    let port: Rule = Rule::new(
        Action::Allow,
        Target::Port {
            port: 25565,
        },
        Expiry::Forever,
    );
    return vec![folder, program, port];
}

/// Rules of every shape round-trip through the versioned JSON file,
/// including a folder's stored exception.
#[test]
fn rules_round_trip_through_versioned_json_file() {
    let folder: PathBuf = test_folder("round-trip");
    let path: PathBuf = folder.join("rules.json");
    let stored: StoredRules = StoredRules::new(sample_rules());
    write_rules_file(&path, &stored).expect("the rules file is written");
    let text: String = fs::read_to_string(&path).expect("the rules file is readable");
    assert!(text.contains("\"version\": 1"));
    assert!(text.contains("\"kind\": \"folder\""));
    assert!(text.contains("\"until_restart\""));
    assert!(text.ends_with('\n'));
    let read_back: StoredRules = read_rules_file(&path).expect("the rules file is read");
    assert_eq!(read_back, stored);
}

/// A newer version is refused on read and on write with a plain message,
/// and the newer file is never overwritten.
#[test]
fn newer_version_is_refused_and_never_overwritten() {
    let folder: PathBuf = test_folder("newer-version");
    let path: PathBuf = folder.join("rules.json");
    let newer_text: &str = "{\n  \"version\": 2,\n  \"rules\": []\n}\n";
    fs::write(&path, newer_text).expect("the newer file is written");
    let read_error: StoreError = read_rules_file(&path).expect_err("a newer version is refused");
    assert_eq!(
        read_error,
        StoreError::NewerVersion {
            found: 2,
            supported: RULES_FILE_VERSION,
        }
    );
    let read_message: String = read_error.to_string();
    assert!(read_message.contains("newer version of wfwc"));
    assert!(read_message.contains("format version 2"));
    assert!(read_message.contains("format version 1"));
    assert!(read_message.contains("left unchanged"));

    let stored: StoredRules = StoredRules::new(Vec::new());
    let write_error: StoreError =
        write_rules_file(&path, &stored).expect_err("a newer file is not overwritten");
    assert_eq!(
        write_error,
        StoreError::NewerVersion {
            found: 2,
            supported: RULES_FILE_VERSION,
        }
    );
    let unchanged: String = fs::read_to_string(&path).expect("the newer file still reads");
    assert_eq!(unchanged, newer_text);
}

/// An older version is refused on read and write,
/// and a versioned value this build does not write is refused too.
#[test]
fn unsupported_version_is_refused() {
    let folder: PathBuf = test_folder("older-version");
    let path: PathBuf = folder.join("rules.json");
    fs::write(&path, "{\"version\": 0, \"rules\": []}\n").expect("the older file is written");
    let read_error: StoreError = read_rules_file(&path).expect_err("an older version is refused");
    assert_eq!(
        read_error,
        StoreError::UnsupportedVersion {
            found: 0,
            supported: RULES_FILE_VERSION,
        }
    );
    assert!(read_error.to_string().contains("format version 0"));
    let older: StoredRules = StoredRules {
        version: 0,
        rules: Vec::new(),
    };
    assert_eq!(
        write_rules_file(&path, &older).expect_err("an older value is refused"),
        StoreError::UnsupportedVersion {
            found: 0,
            supported: RULES_FILE_VERSION,
        }
    );
    let newer: StoredRules = StoredRules {
        version: 2,
        rules: Vec::new(),
    };
    let newer_path: PathBuf = folder.join("newer.json");
    assert_eq!(
        write_rules_file(&newer_path, &newer).expect_err("a newer value is refused"),
        StoreError::NewerVersion {
            found: 2,
            supported: RULES_FILE_VERSION,
        }
    );
}

/// Broken JSON and a missing or wrong version field are refused with plain text.
#[test]
fn invalid_json_and_bad_version_are_refused() {
    let folder: PathBuf = test_folder("invalid-json");
    let cases: Vec<&str> = vec![
        "not json",
        "{}",
        "{\"version\": \"1\"}",
        "{\"version\": 4294967296}",
        "{\"version\": 1, \"rules\": \"wrong\"}",
    ];
    for (index, text) in cases.iter().enumerate() {
        let path: PathBuf = folder.join(format!("case-{index}.json"));
        fs::write(&path, text).expect("the invalid file is written");
        // `expect_err` turns a wrong `Ok` into a test failure and gives us the error to inspect.
        let error: StoreError = read_rules_file(&path).expect_err("invalid rules are refused");
        assert!(
            matches!(error, StoreError::InvalidJson(_)),
            "{text:?} gave {error:?}"
        );
        assert!(error.to_string().contains("not valid rules JSON"));
    }
}

/// A missing file or a folder that does not exist reports the path and system message.
#[test]
fn missing_file_and_unwritable_path_report_io_errors() {
    let folder: PathBuf = test_folder("io-errors");
    let missing: PathBuf = folder.join("missing.json");
    let read_error: StoreError = read_rules_file(&missing).expect_err("the file is missing");
    // `match` extracts the error fields to inspect the path and message.
    let StoreError::Io {
        path,
        message,
    } = &read_error
    else {
        panic!("expected an input/output error");
    };
    assert_eq!(path, &missing.display().to_string());
    assert!(!message.is_empty());
    assert!(read_error.to_string().contains("cannot use the rules file"));
    let stored: StoredRules = StoredRules::new(Vec::new());
    let unwritable: PathBuf = folder.join("no-such-folder").join("rules.json");
    let write_error: StoreError =
        write_rules_file(&unwritable, &stored).expect_err("the parent folder is missing");
    assert!(matches!(write_error, StoreError::Io { .. }));
}

/// An existing file that is not newer JSON is replaced by a current write,
/// and a current file can be written again.
#[test]
fn non_newer_existing_files_are_replaced() {
    let folder: PathBuf = test_folder("replace");
    let stored: StoredRules = StoredRules::new(sample_rules());
    let corrupt_path: PathBuf = folder.join("corrupt.json");
    fs::write(&corrupt_path, "not json").expect("the corrupt file is written");
    write_rules_file(&corrupt_path, &stored).expect("a corrupt file is replaced");
    assert_eq!(
        read_rules_file(&corrupt_path).expect("the written rules read"),
        stored
    );
    let bad_version_path: PathBuf = folder.join("bad-version.json");
    fs::write(&bad_version_path, "{\"version\": \"old\"}\n")
        .expect("the bad version file is written");
    write_rules_file(&bad_version_path, &stored).expect("a non-numeric version is replaced");
    assert_eq!(
        read_rules_file(&bad_version_path).expect("the written rules read"),
        stored
    );
    let current_path: PathBuf = folder.join("current.json");
    write_rules_file(&current_path, &stored).expect("the first write works");
    write_rules_file(&current_path, &stored).expect("the second write works");
    assert_eq!(
        read_rules_file(&current_path).expect("the written rules read"),
        stored
    );
}
