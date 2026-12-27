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
/// The standard library's files.
/// Why:
/// The tests look at the files from outside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile, stat } from 'node:fs/promises';
/// ```
use std::fs;

/// What:
/// The part that reads permissions as a number on Unix.
/// Why:
/// The tests check who may use the replaced file on Unix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `statSync(path).mode`.
/// ```
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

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
use crate::a_folder_for_one_test::fixture;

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

/// What:
/// Who may use the files of these tests on Unix.
/// Why:
/// The mode is checked after the file is replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ASKED_FOR = { mode: 0o640 };
/// ```
#[cfg(unix)]
const ASKED_FOR: Access = Access {
    mode: 0o640,
    group: None,
};

/// What:
/// The Windows value that names no mode and no group.
/// Why:
/// The same tests run on Windows,
/// where the access list is kept by the write itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ASKED_FOR = {};
/// ```
#[cfg(not(unix))]
const ASKED_FOR: Access = Access {};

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
    #[cfg(unix)]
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
