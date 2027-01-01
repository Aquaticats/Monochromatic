// What:     Unit tests for `dialog_backend.rs`, pulled in by `#[cfg(test)] #[path = "dialog_backend_tests.rs"] mod tests;`.
// Why:      PB5: the program search is exercised with disposable folders, and the message must tell the user how to go on.

use super::*;

/// What:
/// `scratch` makes an empty disposable folder.
/// Why:
/// the search must never depend on the real PATH of the machine running the tests.
fn scratch(tag: &str) -> std::path::PathBuf {
    let nanos: u128 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| return elapsed.as_nanos());
    let dir = crate::test_scratch::scratch_root().join(format!(
        "music-player-dialog-{}-{nanos}-{tag}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("the scratch folder is created");
    return dir;
}

/// What:
/// `make_executable` gives a stub the executable bit Unix search requires.
/// Why:
/// the other targets' program search checks only that the file exists.
#[cfg(unix)]
fn make_executable(path: &std::path::Path) {
    let mut permissions = std::fs::metadata(path)
        .expect("the stub exists")
        .permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(path, permissions).expect("the stub is made executable");
}

/// What:
/// `make_executable` is a no-op where the executable bit does not exist.
/// Why:
/// the same test body runs on Windows and macOS.
#[cfg(not(unix))]
fn make_executable(_path: &std::path::Path) {}

#[test]
fn a_program_in_a_listed_folder_is_found() {
    let first = scratch("first");
    let second = scratch("second");
    let stub = second.join("zenity");
    std::fs::write(&stub, b"#!/bin/sh\n").expect("the stub is written");
    make_executable(&stub);
    let joined = std::env::join_paths([&first, &second]).expect("the folders join");
    assert!(executable_on_path("zenity", &joined));
    std::fs::remove_dir_all(&first).ok();
    std::fs::remove_dir_all(&second).ok();
}

#[test]
fn a_program_that_is_in_no_listed_folder_is_not_found() {
    let only = scratch("only");
    let joined = std::env::join_paths([&only]).expect("the folder joins");
    assert!(!executable_on_path("zenity", &joined));
    assert!(!executable_on_path("zenity", OsStr::new("")));
    std::fs::remove_dir_all(&only).ok();
}

#[test]
fn the_found_program_is_named_by_its_absolute_path_in_the_first_folder_that_has_it() {
    let first = scratch("first-wins");
    let second = scratch("second-loses");
    let first_stub = first.join("zenity");
    let second_stub = second.join("zenity");
    std::fs::write(&first_stub, b"#!/bin/sh\n").expect("the first stub is written");
    std::fs::write(&second_stub, b"#!/bin/sh\n").expect("the second stub is written");
    make_executable(&first_stub);
    make_executable(&second_stub);
    let joined = std::env::join_paths([&first, &second]).expect("the folders join");
    assert_eq!(resolve_on_path("zenity", &joined), Some(first_stub));
    std::fs::remove_dir_all(&first).ok();
    std::fs::remove_dir_all(&second).ok();
}

#[test]
fn a_folder_named_like_the_program_is_not_the_program() {
    let only = scratch("folder");
    std::fs::create_dir_all(only.join("zenity")).expect("the folder is created");
    let joined = std::env::join_paths([&only]).expect("the folder joins");
    assert!(!executable_on_path("zenity", &joined));
    std::fs::remove_dir_all(&only).ok();
}

#[test]
fn the_message_names_the_cause_and_both_ways_forward_in_plain_words() {
    assert!(NO_DIALOG_MESSAGE.contains("folder chooser"));
    assert!(NO_DIALOG_MESSAGE.contains("Install zenity"));
    assert!(NO_DIALOG_MESSAGE.contains("start the player with a folder"));
    assert!(!NO_DIALOG_MESSAGE.contains("portal"), "no jargon");
    assert!(!NO_DIALOG_MESSAGE.contains('—') && !NO_DIALOG_MESSAGE.contains('–'));
}

#[test]
fn a_chooser_is_missing_only_when_neither_zenity_nor_the_portal_is_there() {
    assert!(no_chooser_can_open(false, false));
    assert!(!no_chooser_can_open(true, false));
    assert!(!no_chooser_can_open(false, true));
    assert!(!no_chooser_can_open(true, true));
}

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

#[cfg(unix)]
/// What:
/// `write_program` writes a stand-in `zenity` in `directory` with the given Unix mode.
/// Why:
/// the search tests need both an executable and a file without the executable bit.
fn write_program(
    directory: &std::path::Path,
    mode: u32,
) {
    let path = directory.join(ZENITY);
    std::fs::write(&path, b"#!/bin/sh\n").expect("the stub is written");
    let mut permissions = std::fs::metadata(&path)
        .expect("the stub exists")
        .permissions();
    permissions.set_mode(mode);
    std::fs::set_permissions(&path, permissions).expect("the stub mode is set");
}

#[cfg(unix)]
#[test]
fn a_program_without_the_executable_bit_is_not_found() {
    let only = scratch("not-executable");
    write_program(&only, 0o644);
    let joined = std::env::join_paths([&only]).expect("the folder joins");
    assert!(!executable_on_path("zenity", &joined));
    assert_eq!(resolve_on_path("zenity", &joined), None);
    std::fs::remove_dir_all(&only).ok();
}

#[cfg(unix)]
#[test]
fn a_non_executable_zenity_is_skipped_for_a_later_executable_one() {
    let first = scratch("first-broken");
    let second = scratch("second-working");
    write_program(&first, 0o644);
    write_program(&second, 0o755);
    let joined = std::env::join_paths([&first, &second]).expect("the folders join");
    assert_eq!(
        resolve_on_path("zenity", &joined),
        Some(second.join("zenity"))
    );
    std::fs::remove_dir_all(&first).ok();
    std::fs::remove_dir_all(&second).ok();
}

#[cfg(target_os = "linux")]
#[test]
fn an_unanswered_portal_probe_counts_as_maybe_available() {
    assert!(portal_available_from(Err(()), None));
    assert!(portal_available_from(Ok(false), Some(Err(()))));
    assert!(portal_available_from(Ok(true), None));
    assert!(!portal_available_from(Ok(false), Some(Ok(Vec::new()))));
    assert!(portal_available_from(
        Ok(false),
        Some(Ok(vec![PORTAL.to_string()]))
    ));
}
