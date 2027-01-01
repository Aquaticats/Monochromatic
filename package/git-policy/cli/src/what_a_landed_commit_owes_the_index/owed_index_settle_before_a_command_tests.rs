//! Controls for settling a landed batch's owed worktree and index bytes.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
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
        cleanup: false,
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
        cleanup: false,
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

/// An owed derived update clears the unmerged stages a concluded merge left at a path
/// whose content the merge left as the old tree held it.
#[test]
fn an_owed_derived_update_clears_an_unmerged_path_the_landing_left_as_the_old_tree_had_it() {
    let root: PathBuf = fixture("settle-owed-derived-unmerged");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), "base\n").expect("write a.txt");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(repo.as_path(), &["switch", "--quiet", "--create", "other"]);
    std::fs::write(repo.join("a.txt"), "other\n").expect("write other");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=other"],
    );
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("a.txt"), "main\n").expect("write main");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main"],
    );
    let old: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let tree: String = git_text(repo.as_path(), &["rev-parse", "HEAD^{tree}"]);
    let merged = git_output(
        repo.as_path(),
        &["merge", "--no-commit", "--no-ff", "other"],
    );
    assert_eq!(merged.status.code(), Some(1), "the merge conflicts");
    let new: String = git_text(
        repo.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            old.as_str(),
            "-p",
            "other",
            "-m",
            "merge",
        ],
    );
    git(
        repo.as_path(),
        &["update-ref", "refs/heads/main", new.as_str()],
    );
    for name in ["MERGE_HEAD", "MERGE_MSG", "MERGE_MODE"] {
        let _removed = std::fs::remove_file(repo.join(".git").join(name));
    }
    let git_dir: PathBuf = repo.join(".git");
    let owed: Owed = Owed {
        seq: 1,
        repository: repo.clone(),
        git_dir: git_dir.clone(),
        index: repo.join(".git").join("index"),
        reference: String::from("refs/heads/main"),
        old,
        new,
        paths: Vec::new(),
        derived: true,
        cleanup: true,
        corrections: Vec::new(),
    };
    assert!(
        crate::what_a_landed_commit_owes_the_index::owed_index_update::write(&owed).is_some(),
        "the owed record is written"
    );
    let context = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let settled: usize = settle_owed_index_updates(
        &context,
        repo.as_path(),
        git_dir.as_path(),
        repo.join(".git").join("index").as_path(),
    )
    .expect("settled");
    assert_eq!(settled, 1, "the record is settled");
    assert_eq!(
        git_text(repo.as_path(), &["ls-files", "--unmerged"]),
        "",
        "no unmerged entry is left"
    );
    assert_eq!(
        git_text(repo.as_path(), &["show", ":a.txt"]),
        "main",
        "the path takes the landed commit's content"
    );
    remove(root.as_path());
}

/// A repository whose `git stash pop` leaves `conflict.txt` with three conflict stages,
/// while a commit changed only `a.txt` from `old` to the current branch tip.
/// The live index is still the old branch's,
/// as a landed batch that owes its index update leaves it.
fn a_repository_with_a_stash_pop_conflict(name: &str) -> (PathBuf, PathBuf, String, String) {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), "base\n").expect("write a.txt");
    std::fs::write(repo.join("conflict.txt"), "base\n").expect("write conflict.txt");
    git(repo.as_path(), &["add", "--", "a.txt", "conflict.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    std::fs::write(repo.join("conflict.txt"), "stashed\n").expect("write stashed conflict");
    git(
        repo.as_path(),
        &["stash", "push", "--quiet", "--", "conflict.txt"],
    );
    std::fs::write(repo.join("conflict.txt"), "branch\n").expect("write branch conflict");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=branch"],
    );
    let old: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    std::fs::write(repo.join("a.txt"), "landed\n").expect("write landed a.txt");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=landed"],
    );
    let new: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    git(repo.as_path(), &["read-tree", old.as_str()]);
    let popped = git_output(repo.as_path(), &["stash", "pop"]);
    assert_ne!(popped.status.code(), Some(0), "the stash pop conflicts");
    assert_eq!(
        git_text(
            repo.as_path(),
            &[
                "ls-files",
                "--unmerged",
                "--format=%(stage)",
                "--",
                "conflict.txt"
            ]
        )
        .lines()
        .collect::<Vec<_>>(),
        vec!["1", "2", "3"],
        "all three stages stand before the owed update settles"
    );
    return (root, repo, old, new);
}

/// An ordinary commit's owed index update leaves a `git stash pop` conflict
/// on a file the commit does not touch as it stands.
#[test]
fn an_owed_update_of_an_ordinary_commit_leaves_a_stash_pop_conflict_alone() {
    let (root, repo, old, new) =
        a_repository_with_a_stash_pop_conflict("settle-owed-ordinary-stash-pop");
    let git_dir: PathBuf = repo.join(".git");
    let owed: Owed = Owed {
        seq: 1,
        repository: repo.clone(),
        git_dir: git_dir.clone(),
        index: git_dir.join("index"),
        reference: String::from("refs/heads/main"),
        old,
        new,
        paths: Vec::new(),
        derived: true,
        cleanup: false,
        corrections: Vec::new(),
    };
    assert!(
        crate::what_a_landed_commit_owes_the_index::owed_index_update::write(&owed).is_some(),
        "the owed record is written"
    );
    let context = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let settled: usize = settle_owed_index_updates(
        &context,
        repo.as_path(),
        git_dir.as_path(),
        git_dir.join("index").as_path(),
    )
    .expect("settled");
    assert_eq!(settled, 1, "the record is settled");
    assert_eq!(
        git_text(
            repo.as_path(),
            &[
                "ls-files",
                "--unmerged",
                "--format=%(stage)",
                "--",
                "conflict.txt"
            ]
        )
        .lines()
        .collect::<Vec<_>>(),
        vec!["1", "2", "3"],
        "all three stages of the stash pop's conflict stand"
    );
    assert_eq!(
        git_text(repo.as_path(), &["show", ":a.txt"]),
        "landed",
        "the commit's own path takes its content"
    );
    remove(root.as_path());
}

/// An owed record written before the cleanup word clears no unmerged entry:
/// the word's absence says the commit concluded no operation.
#[test]
fn an_owed_record_without_the_cleanup_word_clears_no_unmerged_entry() {
    let (root, repo, old, new) =
        a_repository_with_a_stash_pop_conflict("settle-owed-legacy-record");
    let git_dir: PathBuf = repo.join(".git");
    let owed: Owed = Owed {
        seq: 1,
        repository: repo.clone(),
        git_dir: git_dir.clone(),
        index: git_dir.join("index"),
        reference: String::from("refs/heads/main"),
        old,
        new,
        paths: Vec::new(),
        derived: true,
        cleanup: false,
        corrections: Vec::new(),
    };
    let encoded: String =
        crate::what_a_landed_commit_owes_the_index::the_record_of_an_owed_index_update::encode(
            &owed,
        );
    let mut value: serde_json::Value = serde_json::from_str(encoded.as_str()).expect("JSON");
    let removed: Option<serde_json::Value> =
        value.as_object_mut().expect("object").remove("cleanup");
    assert_eq!(
        removed,
        Some(serde_json::Value::Bool(false)),
        "the encoder writes the cleanup word"
    );
    let path: PathBuf =
        crate::what_a_landed_commit_owes_the_index::the_record_of_an_owed_index_update::path_of(
            git_dir.as_path(),
            owed.seq,
        );
    std::fs::create_dir_all(path.parent().expect("the record folder"))
        .expect("the record folder is made");
    std::fs::write(path.as_path(), format!("{value}\n").as_str())
        .expect("the legacy record is written");
    let context = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let settled: usize = settle_owed_index_updates(
        &context,
        repo.as_path(),
        git_dir.as_path(),
        git_dir.join("index").as_path(),
    )
    .expect("settled");
    assert_eq!(settled, 1, "the record is settled");
    assert_eq!(
        git_text(
            repo.as_path(),
            &[
                "ls-files",
                "--unmerged",
                "--format=%(stage)",
                "--",
                "conflict.txt"
            ]
        )
        .lines()
        .collect::<Vec<_>>(),
        vec!["1", "2", "3"],
        "all three stages of the stash pop's conflict stand"
    );
    remove(root.as_path());
}
