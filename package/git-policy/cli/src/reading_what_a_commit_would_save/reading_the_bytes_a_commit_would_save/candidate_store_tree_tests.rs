//! What:
//! Disposable-repository controls for the `HEAD` tree listing.
//! Why:
//! The listing is what a policy compares the candidate state with;
//! it must name every file of `HEAD` with its mode,
//! from any directory,
//! and nothing before the first commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const records = await store.headTreeRecords(); // every file of HEAD
//! ```
#![cfg(unix)]

/// Import the store under test and its sibling fixtures.
use super::CandidateStore;
/// The store's fixtures:
/// a store over real Git,
/// an object name,
/// and a worktree writer.
use super::tests::{
    rev_parse,
    store,
    write,
};
/// The mode a record carries.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::{
    CandidateMode,
    ObjectId,
};
/// The record a pushed tree lists.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_diff_records::CandidateRecord;
/// The record under test.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_tree_listings::TreeRecord;
/// Shared fixture directories and real Git.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
/// Unix permission bits,
/// for the executable file.
use std::os::unix::fs::PermissionsExt;
/// Owned filesystem paths.
use std::path::PathBuf;

/// Every file of `HEAD` is listed with its mode and object,
/// sorted as Git sorts,
/// nested directories included;
/// staged and worktree changes after the commit are not.
#[test]
fn lists_every_file_of_head_with_its_mode() {
    let root: PathBuf = fixture("store-head-tree");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::create_dir_all(repo.join("deep/er")).expect("directories");
    write(repo.as_path(), b"deep/er/file.txt", b"nested\n");
    write(repo.as_path(), b"run.sh", b"#!/bin/sh\n");
    std::fs::set_permissions(repo.join("run.sh"), std::fs::Permissions::from_mode(0o755))
        .expect("executable");
    std::os::unix::fs::symlink("run.sh", repo.join("link")).expect("link");
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=files"]);
    write(repo.as_path(), b"later.txt", b"after the commit\n");
    git(repo.as_path(), &["add", "later.txt"]);
    let mut subject: CandidateStore = store(repo.join("deep").as_path());
    let records: Vec<TreeRecord> = subject.head_tree_records().expect("tree");
    assert_eq!(
        records,
        vec![
            TreeRecord {
                mode: CandidateMode::Regular,
                object: rev_parse(repo.as_path(), "HEAD:deep/er/file.txt"),
                path: b"deep/er/file.txt".to_vec(),
            },
            TreeRecord {
                mode: CandidateMode::Symlink,
                object: rev_parse(repo.as_path(), "HEAD:link"),
                path: b"link".to_vec(),
            },
            TreeRecord {
                mode: CandidateMode::Executable,
                object: rev_parse(repo.as_path(), "HEAD:run.sh"),
                path: b"run.sh".to_vec(),
            },
        ]
    );
    remove(root.as_path());
}

/// Before the first commit there is no `HEAD`,
/// so there are no records and no listing runs.
#[test]
fn unborn_head_has_no_records() {
    let root: PathBuf = fixture("store-head-tree-unborn");
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(&repo).expect("repository directory");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    write(repo.as_path(), b"staged.txt", b"staged\n");
    git(repo.as_path(), &["add", "staged.txt"]);
    let mut subject: CandidateStore = store(repo.as_path());
    assert_eq!(subject.head_tree_records().expect("tree"), Vec::new());
    remove(root.as_path());
}

/// A listing Git refuses is reported with Git's message.
#[test]
fn a_failed_listing_is_reported() {
    let root: PathBuf = fixture("store-head-tree-failed");
    let repo: PathBuf = repository(root.as_path(), "repo");
    write(repo.as_path(), b"file.txt", b"content\n");
    git(repo.as_path(), &["add", "file.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=file"]);
    let head: String =
        String::from_utf8(git(repo.as_path(), &["rev-parse", "HEAD:"]).stdout).expect("tree name");
    // Removing the commit's tree object makes `ls-tree` fail while `HEAD` still resolves.
    let tree: &str = head.trim();
    let object: PathBuf = repo.join(".git/objects").join(&tree[..2]).join(&tree[2..]);
    std::fs::remove_file(object).expect("remove the tree object");
    let mut subject: CandidateStore = store(repo.as_path());
    let error = subject.head_tree_records().expect_err("listing fails");
    assert!(error.message.contains("ls-tree"), "{}", error.message);
    remove(root.as_path());
}

/// What:
///  One store lists a commit once and answers its own repeat from memory,
///  and a second store lists the same commit again.
/// Why:
///  The policies before a commit ask one store for the same commit's files more than once,
///  and each listing is a Git start that reads every tree of a repository with tens of thousands of files (measured:
///  41 ms warm for 20,740 files).
///  The answer lives on the store that made it rather than in a process-wide slot behind a lock (owner:
///  "use as few locks as possible");
///  removing the tree object between the asks makes a listing by Git fail,
///  so an answer proves
///       that Git was not asked again,
///  and a second store's failure proves it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const listed = store.headTreeRecords(); rm(treeObject); expect(store.headTreeRecords()).toEqual(listed); expect(other.headTreeRecords()).rejects.toThrow();
/// ```
#[test]
fn a_store_lists_a_commit_once_and_a_second_store_lists_it_again() {
    let root: PathBuf = fixture("store-head-tree-once");
    let repo: PathBuf = repository(root.as_path(), "repo");
    write(repo.as_path(), b"file.txt", b"content\n");
    git(repo.as_path(), &["add", "file.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=file"]);
    let mut first: CandidateStore = store(repo.as_path());
    let listed: Vec<TreeRecord> = first.head_tree_records().expect("first listing");
    assert_eq!(listed.len(), 1, "the commit holds one file");
    let head: String =
        String::from_utf8(git(repo.as_path(), &["rev-parse", "HEAD:"]).stdout).expect("tree name");
    let tree: &str = head.trim();
    std::fs::remove_file(repo.join(".git/objects").join(&tree[..2]).join(&tree[2..]))
        .expect("remove the tree object");
    assert_eq!(
        first.head_tree_records().expect("answered without Git"),
        listed
    );
    let mut second: CandidateStore = store(repo.as_path());
    let refused: crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::failures_of_reading_candidates::CandidateError = second
        .head_tree_records()
        .expect_err("a second store lists again");
    assert!(refused.message.contains("ls-tree"), "{}", refused.message);
    remove(root.as_path());
}

/// A pushed tree lists a name that is not UTF-8 by its exact bytes.
#[test]
fn a_pushed_tree_lists_a_name_that_is_not_utf8_exactly() {
    if !in_a_fixture_root_taking_any_name(
        "reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::owner_of_candidate_versions::tree_tests::a_pushed_tree_lists_a_name_that_is_not_utf8_exactly",
    ) {
        return;
    }
    let root: PathBuf = fixture("store-pushed-tree-bytes");
    let repo: PathBuf = repository(root.as_path(), "repo");
    write(repo.as_path(), b"bad\xff.txt", b"bytes\n");
    write(repo.as_path(), b"plain.txt", b"text\n");
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=files"]);
    let tree: ObjectId = rev_parse(repo.as_path(), "HEAD^{tree}");
    let mut subject: CandidateStore = store(repo.as_path());
    let records: Vec<CandidateRecord> = subject.tree_records(&tree).expect("tree records");
    let paths: Vec<&[u8]> = records
        .iter()
        .map(|record| {
            return record.path.as_slice();
        })
        .collect();
    assert_eq!(
        paths,
        vec![b"bad\xff.txt".as_slice(), b"plain.txt".as_slice()]
    );
    remove(root.as_path());
}
