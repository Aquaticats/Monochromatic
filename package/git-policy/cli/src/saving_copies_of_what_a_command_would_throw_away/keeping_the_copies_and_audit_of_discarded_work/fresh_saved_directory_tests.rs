//! What:
//!  The operation in progress,
//! the paths the index marks as unmerged,
//! and the directory each save of a command is put in beside the audit log.
//! Why:
//!  The reading of the operation and of the conflicted set decides what a refusal may claim,
//!  and the same-second rule decides whether a second save lands on the first one's copy;
//!  a save that is silently lost is work a person was told was kept.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(freshSavedDirectory(commonDir, milliseconds)).toBe('<discarded>/2026-11-02T14-01-07');
//! ```

use super::{
    fresh_saved_directory,
    stamp,
};
use crate::reading_what_git_saved_on_disk::reading_branches_tags_and_markers::operation_in_progress::{
    Operation,
    conflicted_paths,
    operation_in_progress,
};
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::IndexEntry;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// An index entry at `stage` for `path`.
fn entry(
    path: &str,
    stage: u8,
) -> IndexEntry {
    return IndexEntry {
        path: path.as_bytes().to_vec(),
        mode: 0o100_644,
        id: vec![0; 20],
        stage,
        extended: 0,
    };
}

/// A set of conflicted paths from text.
fn set(paths: &[&str]) -> BTreeSet<Vec<u8>> {
    return paths
        .iter()
        .map(|each| {
            return each.as_bytes().to_vec();
        })
        .collect();
}

/// A path is conflicted when any of its entries is at stage 1,
/// 2 or 3,
/// however many entries it has.
#[test]
fn conflicted_paths_are_the_unmerged_entries() {
    let entries = vec![
        entry("a.rs", 0),
        entry("b.rs", 1),
        entry("b.rs", 2),
        entry("b.rs", 3),
        entry("c.rs", 2),
        entry("d.rs", 0),
    ];
    assert_eq!(conflicted_paths(entries.as_slice()), set(&["b.rs", "c.rs"]));
    assert_eq!(conflicted_paths(&[]), set(&[]));
}

/// Each state file names its operation;
/// `am` shares the rebase directory and is not one of them.
#[test]
fn the_operation_in_progress_is_read_from_the_state_files() {
    let root: PathBuf = fixture("sides-operation");
    assert_eq!(operation_in_progress(root.as_path()), None);
    for (file, expected) in [
        ("MERGE_HEAD", Operation::Merge),
        ("CHERRY_PICK_HEAD", Operation::CherryPick),
        ("REVERT_HEAD", Operation::Revert),
    ] {
        std::fs::write(root.join(file), b"0\n").expect("state file");
        assert_eq!(
            operation_in_progress(root.as_path()),
            Some(expected),
            "{file}"
        );
        std::fs::remove_file(root.join(file)).expect("remove");
    }
    std::fs::create_dir(root.join("rebase-merge")).expect("merge backend");
    assert_eq!(
        operation_in_progress(root.as_path()),
        Some(Operation::Rebase)
    );
    std::fs::remove_dir(root.join("rebase-merge")).expect("remove");
    std::fs::create_dir(root.join("rebase-apply")).expect("apply backend");
    assert_eq!(
        operation_in_progress(root.as_path()),
        None,
        "an am keeps rebase-apply without rebasing"
    );
    std::fs::write(root.join("rebase-apply/applying"), b"").expect("am");
    assert_eq!(operation_in_progress(root.as_path()), None);
    std::fs::write(root.join("rebase-apply/rebasing"), b"").expect("rebase");
    assert_eq!(
        operation_in_progress(root.as_path()),
        Some(Operation::Rebase)
    );
    remove(root.as_path());
}

/// The directory of a save is named for the second it was made in,
/// and a second save in that same second takes the next free numbered sibling,
/// so no save is put where another one's copy already is.
#[test]
fn a_second_save_in_the_same_second_gets_its_own_directory() {
    let base: PathBuf = fixture("sides-two-saves");
    let common: PathBuf = base.join("common");
    std::fs::create_dir_all(&common).expect("common directory");
    let milliseconds: i64 = 1_793_628_067_000;
    let named: String = stamp(milliseconds);
    assert_eq!(named, "2026-11-02T14-01-07");
    let first: PathBuf = fresh_saved_directory(common.as_path(), milliseconds).expect("first");
    let second: PathBuf = fresh_saved_directory(common.as_path(), milliseconds).expect("second");
    let numbered: String = format!("{named}-1");
    let first_name: Option<&str> = first.file_name().and_then(|each| {
        return each.to_str();
    });
    let second_name: Option<&str> = second.file_name().and_then(|each| {
        return each.to_str();
    });
    assert_eq!(first_name, Some(named.as_str()));
    assert_eq!(second_name, Some(numbered.as_str()));
    assert!(first.is_dir() && second.is_dir(), "{first:?} {second:?}");
    remove(base.as_path());
}

/// A place where a file stands cannot hold a save's directory,
/// and the system's own refusal is the answer,
/// never a save reported as made.
#[test]
fn a_place_that_is_a_file_cannot_hold_a_save() {
    let base: PathBuf = fixture("sides-place-is-a-file");
    let common: PathBuf = base.join("common");
    std::fs::create_dir_all(&common).expect("common directory");
    std::fs::write(common.join("monochromatic-git-policy-cli"), b"in the way").expect("blocker");
    let failure = fresh_saved_directory(common.as_path(), 0).expect_err("no place");
    assert_eq!(failure.kind(), std::io::ErrorKind::NotADirectory);
    remove(base.as_path());
}
