//! Controls for settling a landed batch's owed worktree and index bytes.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;

/// What:
///  Two owed records are settled each on its own:
///  the first,
///  whose correction cannot be read,
///  keeps its record and is named in the answer,
///  while the second is settled.
#[test]
fn a_record_that_cannot_be_settled_keeps_only_its_own_debt() {
    let root: PathBuf = fixture("settle-one-two-records");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let git_dir: PathBuf = repo.join(".git");
    std::fs::write(repo.join("a.txt"), b"before a\n").expect("a file");
    std::fs::write(repo.join("b.txt"), b"before\n").expect("before file");
    git(repo.as_path(), &["add", "--", "a.txt", "b.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let before_oid_a: String = git_text(repo.as_path(), &["rev-parse", "HEAD:a.txt"]);
    let before_oid: String = git_text(repo.as_path(), &["rev-parse", "HEAD:b.txt"]);
    std::fs::write(repo.join("b.txt"), b"after\n").expect("after file");
    let after_oid: String = git_text(repo.as_path(), &["hash-object", "-w", "--", "b.txt"]);
    std::fs::write(repo.join("b.txt"), b"before\n").expect("back to before");
    let head: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let first: Owed = Owed {
        seq: 1,
        repository: repo.clone(),
        git_dir: git_dir.clone(),
        index: repo.join("index"),
        reference: String::from("refs/heads/main"),
        old: head.clone(),
        new: head.clone(),
        paths: Vec::new(),
        derived: false,
        corrections: vec![CorrectionDebt {
            path: b"a.txt".to_vec(),
            git_mode: String::from("100644"),
            before_oid: before_oid_a,
            after_oid: String::from("0000000000000000000000000000000000000000"),
        }],
    };
    let second: Owed = Owed {
        seq: 2,
        repository: repo.clone(),
        git_dir: git_dir.clone(),
        index: repo.join("index"),
        reference: String::from("refs/heads/main"),
        old: head.clone(),
        new: head,
        paths: Vec::new(),
        derived: false,
        corrections: vec![CorrectionDebt {
            path: b"b.txt".to_vec(),
            git_mode: String::from("100644"),
            before_oid,
            after_oid,
        }],
    };
    assert!(crate::what_a_landed_commit_owes_the_index::owed_index_update::write(&first).is_some());
    assert!(
        crate::what_a_landed_commit_owes_the_index::owed_index_update::write(&second).is_some()
    );
    let context = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let answer: Result<usize, String> = settle_owed_index_updates(
        &context,
        repo.as_path(),
        git_dir.as_path(),
        repo.join("index").as_path(),
    );
    let reason: String = answer.expect_err("the first record cannot be settled");
    assert!(
        reason.contains("batch 1") && !reason.contains("batch 2"),
        "names the first record alone: {reason}"
    );
    assert!(
        crate::what_a_landed_commit_owes_the_index::the_record_of_an_owed_index_update::path_of(
            git_dir.as_path(),
            1
        )
        .exists(),
        "the first record stays"
    );
    assert!(
        !crate::what_a_landed_commit_owes_the_index::the_record_of_an_owed_index_update::path_of(
            git_dir.as_path(),
            2
        )
        .exists(),
        "the second record is settled"
    );
    assert_eq!(
        std::fs::read(repo.join("b.txt")).expect("b file"),
        b"after\n",
        "the second correction was written"
    );
    remove(root.as_path());
}
