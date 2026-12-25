//! What:
//! Replacing a file at once.
//! Why:
//! A failure must leave the old file as it was.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('writing a file in one step', () => {});
//! ```

/// What:
/// The standard library's files,
/// and the part that reads permissions as a number.
/// Why:
/// The tests look at the files from outside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile, stat } from 'node:fs/promises';
/// ```
use std::{
    fs,
    os::unix::fs::PermissionsExt,
};

/// What:
/// A function that makes a folder for one test,
/// which is deleted when the test ends.
/// Why:
/// Every test has files of its own,
/// and they are in the build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The function under test.
/// Why:
/// Each test replaces or fails to replace a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Access, writeInOneStep } from './writing_a_file_in_one_step.ts';
/// ```
use super::{
    Access,
    write_in_one_step,
};

/// Who may use the files of these tests.
const ASKED_FOR: Access = Access {
    mode: 0o640,
    group: None,
};

/// The new contents and the asked-for permissions are there afterwards,
/// and the temporary file is gone.
#[test]
fn a_file_is_replaced_whole() {
    let folder = fixture("replacing-a-file");
    let path = folder.join("file");
    let temporary = folder.join("file.new");
    fs::write(&path, "a much longer old text").expect("writes");
    write_in_one_step(&path, &temporary, b"new", ASKED_FOR).expect("replaces");
    assert_eq!(fs::read(&path).expect("reads"), b"new");
    assert_eq!(
        fs::metadata(&path).expect("is there").permissions().mode() & 0o777,
        0o640
    );
    assert!(!temporary.exists());
}

/// When the last step fails,
/// the unfinished file is removed and what was there stays.
/// A folder in the place of the file makes that step fail.
#[test]
fn a_failure_leaves_no_unfinished_file() {
    let folder = fixture("failing-to-replace");
    let path = folder.join("in_the_way");
    let temporary = folder.join("file.new");
    fs::create_dir(&path).expect("makes a folder");
    write_in_one_step(&path, &temporary, b"new", ASKED_FOR).expect_err("cannot replace a folder");
    assert!(path.is_dir());
    assert!(!temporary.exists());
}
