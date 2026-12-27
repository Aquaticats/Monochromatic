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
