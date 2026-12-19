//! Lookup order
//!  and `PATH` construction on disposable directories.

use super::{
    find_program_in,
    search_path,
};
use std::{
    ffi::OsString,
    fs,
    os::unix::fs::{
        PermissionsExt,
        symlink,
    },
    path::{
        Path,
        PathBuf,
    },
};

fn executable(path: &Path) {
    fs::create_dir_all(path.parent().expect("parent")).expect("directory");
    fs::write(path, "#!/bin/sh\n").expect("program");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("mode");
}

#[test]
fn toolchain_directories_win_over_the_application_path() {
    let root = crate::test_scratch::scratch().expect("directory");
    let tools = root.path().join("tools/bin");
    let stale = root.path().join("stale/bin");
    executable(&tools.join("taplo"));
    executable(&stale.join("taplo"));
    let directories = [tools];
    let found = find_program_in("taplo", root.path(), &directories, &[stale]).expect("found");
    assert_eq!(found, directories[0].join("taplo"));
}

#[test]
fn the_application_path_is_searched_when_the_toolchain_has_no_such_program() {
    let root = crate::test_scratch::scratch().expect("directory");
    let tools = root.path().join("tools/bin");
    let stale = root.path().join("stale/bin");
    fs::create_dir_all(&tools).expect("directory");
    executable(&stale.join("marksman"));
    let inherited = [stale];
    let found = find_program_in("marksman", root.path(), &[tools], &inherited).expect("found");
    assert_eq!(found, inherited[0].join("marksman"));
}

#[test]
fn a_program_that_is_nowhere_is_not_found() {
    let root = crate::test_scratch::scratch().expect("directory");
    assert!(find_program_in("absent", root.path(), &[], &[]).is_none());
}

#[test]
fn a_file_without_execute_permission_is_not_a_program() {
    let root = crate::test_scratch::scratch().expect("directory");
    let directory = root.path().join("bin");
    fs::create_dir_all(&directory).expect("directory");
    fs::write(directory.join("plain"), "").expect("file");
    assert!(find_program_in("plain", root.path(), &[directory], &[]).is_none());
}

#[test]
fn relative_directories_are_never_searched() {
    let root = crate::test_scratch::scratch().expect("directory");
    executable(&root.path().join("bin/taplo"));
    let relative = [PathBuf::from("bin")];
    assert!(find_program_in("taplo", root.path(), &relative, &relative).is_none());
}

#[test]
fn a_command_with_a_separator_is_taken_relative_to_the_project() {
    let root = crate::test_scratch::scratch().expect("directory");
    executable(&root.path().join("node_modules/.bin/server"));
    let found = find_program_in("node_modules/.bin/server", root.path(), &[], &[]).expect("found");
    assert_eq!(found, root.path().join("node_modules/.bin/server"));
    assert!(find_program_in("node_modules/.bin/other", root.path(), &[], &[]).is_none());
}

#[test]
fn a_symlink_to_an_executable_program_is_found() {
    let root = crate::test_scratch::scratch().expect("directory");
    let real = root.path().join("install/bin/taplo");
    executable(&real);
    let links = root.path().join("links");
    fs::create_dir_all(&links).expect("directory");
    symlink(&real, links.join("taplo")).expect("link");
    let found =
        find_program_in("taplo", root.path(), &[], &[links]).expect("symlinked program found");
    assert_eq!(found, root.path().join("links/taplo"));
}

#[test]
fn the_path_lists_toolchain_directories_before_the_inherited_ones() {
    let directories = [
        PathBuf::from("/tools/node/bin"),
        PathBuf::from("/tools/taplo"),
    ];
    let path = search_path(&directories, Some(OsString::from("/usr/bin:/bin"))).expect("path");
    assert_eq!(path, "/tools/node/bin:/tools/taplo:/usr/bin:/bin");
    assert_eq!(
        search_path(&directories, None).expect("path"),
        "/tools/node/bin:/tools/taplo"
    );
}

#[test]
fn directories_that_cannot_stand_in_a_path_are_left_out_and_the_others_kept_whole() {
    let directories = [
        PathBuf::from("/tools/with:colon/bin"),
        PathBuf::from("/tools/with space/bin"),
        PathBuf::from("/tools/it's \"quoted\"/bin"),
        PathBuf::from("/tools/-dash/bin"),
        PathBuf::from("/tools/new\nline/bin"),
    ];
    let path = search_path(&directories, Some(OsString::from("/usr/bin"))).expect("path");
    let entries: Vec<&str> = path.split(':').collect();
    assert_eq!(
        entries,
        [
            "/tools/with space/bin",
            "/tools/it's \"quoted\"/bin",
            "/tools/-dash/bin",
            "/tools/new\nline/bin",
            "/usr/bin"
        ]
    );
}
