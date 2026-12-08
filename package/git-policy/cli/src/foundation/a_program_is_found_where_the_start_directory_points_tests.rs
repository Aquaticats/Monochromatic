//! Finding a program on the person's search path:
//! the first match wins in the order of the path,
//! a relative entry names the absolute file the lookup found,
//! and an absent name,
//! a file that is not executable and an absent search path are all "not found".
//!
//! They stand beside `StartDirectory`,
//! because every one of them hands the lookup a directory of the program's own read,
//! and a file the placement data places in `fix-packages-after-copying-a-folder` may name none
//! (`doc/planning/cli-git-source-layout-target-tree.md`,
//! section "Tests that name a higher crate").

use crate::foundation::start_directory::StartDirectory;
use crate::repair::package_repair_command_finding_the_program::find_program;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use std::ffi::OsString;
use std::path::PathBuf;

/// The first matching executable wins,
/// in the order of the search path.
#[test]
fn finds_the_first_executable_in_search_order() {
    let root: PathBuf = fixture("finds-first");
    let first: PathBuf = root.join("first");
    let second: PathBuf = root.join("second");
    std::fs::create_dir_all(&first).expect("first");
    std::fs::create_dir_all(&second).expect("second");
    executable(first.join("tool").as_path(), b"#!/bin/sh\nexit 0\n");
    executable(second.join("tool").as_path(), b"#!/bin/sh\nexit 0\n");
    let search: OsString = std::env::join_paths([&first, &second]).expect("search path");
    assert_eq!(
        find_program(
            "tool",
            Some(search.as_os_str()),
            &StartDirectory::at(std::path::Path::new("/"))
        ),
        Some(first.join("tool"))
    );
    remove(&root);
}

/// What:
///  A program a relative search path entry names is the absolute file the lookup found.
/// Why:
///   An entry without a leading slash means a directory of the working directory the lookup happens in,
/// and every repair starts its tool in the worktree and never in that directory,
/// so a relative program path names the worktree's own directory to the child:
/// the tool the add resolved is then never started,
/// and the worktree keeps the copied links the repair exists to rewrite.
#[test]
fn a_relative_search_entry_names_the_file_the_lookup_found() {
    let root: PathBuf = fixture("finds-relative-entry");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(bin.as_path()).expect("bin");
    executable(bin.join("tool").as_path(), b"#!/bin/sh\nexit 0\n");
    let found: Option<PathBuf> = find_program(
        "tool",
        Some(std::ffi::OsStr::new("bin")),
        &StartDirectory::at(root.as_path()),
    );
    let named: PathBuf = found.expect("the program the relative entry names");
    assert!(
        named.is_absolute(),
        "the child would read {} from its own directory",
        named.display()
    );
    assert_eq!(named, root.join("bin/tool"));
    remove(&root);
}

/// A name that is absent,
/// a file that is not executable and an absent search path are all "not found".
#[test]
fn reports_missing_and_non_executable_programs_as_absent() {
    let root: PathBuf = fixture("finds-absent");
    std::fs::write(root.join("plain"), b"data").expect("plain file");
    let search: OsString = root.clone().into_os_string();
    assert_eq!(
        find_program(
            "absent",
            Some(search.as_os_str()),
            &StartDirectory::at(std::path::Path::new("/"))
        ),
        None
    );
    assert_eq!(
        find_program(
            "plain",
            Some(search.as_os_str()),
            &StartDirectory::at(std::path::Path::new("/"))
        ),
        None
    );
    assert_eq!(
        find_program(
            "plain",
            None,
            &StartDirectory::at(std::path::Path::new("/"))
        ),
        None
    );
    remove(&root);
}
