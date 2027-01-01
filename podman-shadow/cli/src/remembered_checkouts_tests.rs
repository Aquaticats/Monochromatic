//! Tests of finding and remembering main checkouts.

use std::fs;
use std::process::Command;
use std::time::{
    Duration,
    SystemTime,
};

use super::{
    CHECKOUTS_FOLDER_NAME,
    main_checkout_of,
    read_remembered_checkouts,
    record_file_of,
    remember_checkout,
};
use crate::lean::test_support::scratch;

/// Makes a repository with one commit and returns its main checkout and worktree folders.
fn repository_with_worktree(root: &std::path::Path) -> (std::path::PathBuf, std::path::PathBuf) {
    let main: std::path::PathBuf = root.join("main");
    fs::create_dir_all(&main).expect("main folder");
    let made = Command::new("git")
        .args(["init", "--quiet"])
        .arg(&main)
        .status()
        .expect("start git init");
    assert!(made.success(), "git init");
    let committed = Command::new("git")
        .arg("-C")
        .arg(&main)
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--allow-empty",
            "--quiet",
            "-m",
            "fixture",
        ])
        .status()
        .expect("start git commit");
    assert!(committed.success(), "git commit");
    let worktree: std::path::PathBuf = root.join("worktree");
    let added = Command::new("git")
        .arg("-C")
        .arg(&main)
        .args(["worktree", "add", "--detach", "--quiet"])
        .arg(&worktree)
        .status()
        .expect("start git worktree add");
    assert!(added.success(), "git worktree add");
    return (
        main.canonicalize().expect("main path"),
        worktree.canonicalize().expect("worktree path"),
    );
}

#[test]
fn a_worktree_and_its_main_checkout_become_one_record() {
    let root: tempfile::TempDir = scratch();
    let (main, worktree) = repository_with_worktree(root.path());
    let state: std::path::PathBuf = root.path().join("state");
    remember_checkout(&state, &worktree).expect("remember from worktree");
    let first = read_remembered_checkouts(&state).expect("read");
    assert_eq!(first.len(), 1, "{first:?}");
    assert_eq!(first[0].folder, main);
    assert_eq!(main_checkout_of(&main), Some(main.clone()));
    assert_eq!(main_checkout_of(&worktree), Some(main.clone()));
    remember_checkout(&state, &main).expect("remember from main");
    let second = read_remembered_checkouts(&state).expect("read");
    assert_eq!(second.len(), 1, "{second:?}");
    assert_eq!(second[0].folder, main);
}

#[test]
fn a_record_is_touched_at_most_once_a_day() {
    let root: tempfile::TempDir = scratch();
    let checkout: std::path::PathBuf = root.path().join("checkout");
    fs::create_dir_all(checkout.join(".git")).expect("checkout");
    let state: std::path::PathBuf = root.path().join("state");
    remember_checkout(&state, &checkout).expect("first");
    let record: std::path::PathBuf =
        record_file_of(&state, &checkout.canonicalize().expect("canonical"));
    let first_time: SystemTime = fs::metadata(&record)
        .expect("record")
        .modified()
        .expect("time");
    std::thread::sleep(Duration::from_millis(5));
    remember_checkout(&state, &checkout).expect("second");
    let second_time: SystemTime = fs::metadata(&record)
        .expect("record")
        .modified()
        .expect("time");
    assert_eq!(
        first_time, second_time,
        "the record was touched again within a day"
    );
    let old: SystemTime = SystemTime::now()
        .checked_sub(Duration::from_secs(2 * 86_400))
        .expect("two days ago");
    let file = fs::File::options()
        .write(true)
        .open(&record)
        .expect("record");
    file.set_times(fs::FileTimes::new().set_modified(old))
        .expect("set old time");
    remember_checkout(&state, &checkout).expect("third");
    let third_time: SystemTime = fs::metadata(&record)
        .expect("record")
        .modified()
        .expect("time");
    assert!(third_time > old, "the record stayed old");
    assert_eq!(
        state
            .join(CHECKOUTS_FOLDER_NAME)
            .read_dir()
            .expect("checkouts")
            .count(),
        1
    );
}

/// Sets a file's modification time to two days ago.
fn make_old(path: &std::path::Path) {
    let old: SystemTime = SystemTime::now()
        .checked_sub(Duration::from_secs(2 * 86_400))
        .expect("two days ago");
    let file = fs::File::options().write(true).open(path).expect("file");
    file.set_times(fs::FileTimes::new().set_modified(old))
        .expect("old time");
}

#[test]
fn an_empty_record_at_its_own_name_is_written_anew_by_the_next_call() {
    let root: tempfile::TempDir = scratch();
    let checkout: std::path::PathBuf = root.path().join("checkout");
    fs::create_dir_all(checkout.join(".git")).expect("checkout");
    let state: std::path::PathBuf = root.path().join("state");
    remember_checkout(&state, &checkout).expect("remember");
    let canonical: std::path::PathBuf = checkout.canonicalize().expect("canonical");
    let record: std::path::PathBuf = record_file_of(&state, &canonical);
    fs::write(&record, b"").expect("empty record");
    remember_checkout(&state, &checkout).expect("write anew");
    let records = read_remembered_checkouts(&state).expect("read");
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].folder, canonical);
}

#[test]
fn a_record_of_the_old_form_is_written_anew_by_the_next_call() {
    let root: tempfile::TempDir = scratch();
    let checkout: std::path::PathBuf = root.path().join("checkout");
    fs::create_dir_all(checkout.join(".git")).expect("checkout");
    let state: std::path::PathBuf = root.path().join("state");
    remember_checkout(&state, &checkout).expect("remember");
    let canonical: std::path::PathBuf = checkout.canonicalize().expect("canonical");
    let record: std::path::PathBuf = record_file_of(&state, &canonical);
    fs::write(&record, canonical.as_os_str().as_encoded_bytes()).expect("old form");
    let old = read_remembered_checkouts(&state).expect("old form record does not fail the list");
    assert!(old.is_empty(), "{old:?}");
    remember_checkout(&state, &checkout).expect("write anew");
    let records = read_remembered_checkouts(&state).expect("read");
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].folder, canonical);
}

#[test]
fn an_old_staged_file_in_the_state_folder_is_taken_away() {
    let root: tempfile::TempDir = scratch();
    let state: std::path::PathBuf = root.path().join("state");
    fs::create_dir_all(&state).expect("state");
    let old_staged: std::path::PathBuf = state.join(".staged-record-old");
    let fresh_staged: std::path::PathBuf = state.join(".staged-record-fresh");
    fs::write(&old_staged, b"left by a killed write").expect("old staged");
    fs::write(&fresh_staged, b"left by a write just now").expect("fresh staged");
    make_old(&old_staged);
    let records = read_remembered_checkouts(&state).expect("read");
    assert!(records.is_empty(), "{records:?}");
    assert!(!old_staged.exists(), "the old staged file stayed");
    assert!(fresh_staged.exists(), "a fresh staged file was taken away");
}

#[test]
fn an_old_leftover_in_the_records_folder_is_taken_away() {
    let root: tempfile::TempDir = scratch();
    let state: std::path::PathBuf = root.path().join("state");
    let folder: std::path::PathBuf = state.join(CHECKOUTS_FOLDER_NAME);
    fs::create_dir_all(&folder).expect("checkouts folder");
    let old_leftover: std::path::PathBuf = folder.join(".tmpOld");
    let fresh_leftover: std::path::PathBuf = folder.join(".tmpFresh");
    fs::write(&old_leftover, b"").expect("old leftover");
    fs::write(&fresh_leftover, b"").expect("fresh leftover");
    make_old(&old_leftover);
    let records = read_remembered_checkouts(&state).expect("read");
    assert!(records.is_empty(), "{records:?}");
    assert!(!old_leftover.exists(), "the old leftover stayed");
    assert!(fresh_leftover.exists(), "a fresh leftover was taken away");
}
