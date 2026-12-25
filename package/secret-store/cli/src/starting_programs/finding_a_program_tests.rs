//! What:
//! Finding the file of a program.
//! Why:
//! The rules are about this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('finding a program', () => {});
//! ```

/// What:
/// The standard library's files,
/// links and permissions.
/// Why:
/// The tests put programs into folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmod, symlink, writeFile } from 'node:fs/promises';
/// ```
use std::{
    ffi::OsStr,
    fs,
    os::unix::fs::{
        PermissionsExt,
        symlink,
    },
    path::Path,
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
/// Every test calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findProgram } from './finding_a_program.ts';
/// ```
use super::find_program;

/// What:
/// Puts a file into a folder,
/// one that may be started or one that may not.
/// Why:
/// The tests need both.
fn put(
    path: &Path,
    mode: u32,
) {
    fs::write(path, "").expect("writes");
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("can be set");
}

/// The first file that may be started counts,
/// and links are followed.
#[test]
fn the_first_that_can_be_started() {
    let folder = fixture("finding").canonicalize().expect("is there");
    for name in ["a", "b", "c"] {
        fs::create_dir(folder.join(name)).expect("makes a folder");
    }
    put(&folder.join("a/tool"), 0o644);
    put(&folder.join("c/real"), 0o755);
    symlink(folder.join("c/real"), folder.join("b/tool")).expect("links");
    let folders = std::env::join_paths([folder.join("a"), folder.join("gone"), folder.join("b")])
        .expect("can be joined");
    assert_eq!(
        find_program(OsStr::new("tool"), &folders).expect("is found"),
        folder.join("c/real")
    );
    find_program(OsStr::new("other"), &folders).expect_err("is nowhere");
}

/// A path is taken as it is and made complete.
#[test]
fn a_path_is_not_searched() {
    let folder = fixture("finding-a-path").canonicalize().expect("is there");
    put(&folder.join("tool"), 0o755);
    let typed = folder
        .join("../")
        .join(folder.file_name().expect("has a name"))
        .join("tool");
    assert_eq!(
        find_program(typed.as_os_str(), OsStr::new("")).expect("is found"),
        folder.join("tool")
    );
}
