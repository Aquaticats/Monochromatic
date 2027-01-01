//! Controls for the merge message pieces.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
use std::path::PathBuf;

/// The description line of each kind of merged name.
#[test]
fn each_kind_of_name_has_its_own_description() {
    let oid: &str = "0123456789012345678901234567890123456789";
    assert_eq!(
        describe_merge_source("feature", "refs/heads/feature", oid),
        Some(format!("{oid}\t\tbranch 'feature' of .\n"))
    );
    assert_eq!(
        describe_merge_source("v1", "refs/tags/v1", oid),
        Some(format!("{oid}\t\ttag 'v1' of .\n"))
    );
    assert_eq!(
        describe_merge_source("origin/main", "refs/remotes/origin/main", oid),
        Some(format!(
            "{oid}\t\tremote-tracking branch 'origin/main' of .\n"
        ))
    );
    assert_eq!(
        describe_merge_source("0123abc", "", oid),
        Some(format!("{oid}\t\tcommit '0123abc'\n"))
    );
}

/// A name that needs another wording is left to native Git.
#[test]
fn names_with_their_own_wording_are_not_described() {
    let oid: &str = "0123456789012345678901234567890123456789";
    for reference in [
        "feature^",
        "feature~2",
        "HEAD@{1}",
        "main:path",
        "not hex",
        "",
    ] {
        assert_eq!(
            describe_merge_source(reference, "", oid),
            None,
            "{reference:?}"
        );
    }
}

/// The default subject is what Git itself writes for the same merge.
#[test]
fn the_default_message_is_the_one_git_writes() {
    let parent: PathBuf = fixture("merge-message-default");
    let repo: PathBuf = repository(parent.as_path(), "repo");
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("f.txt"), b"f\n").expect("file");
    git(repo.as_path(), &["add", "--", "f.txt"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=feature work"],
    );
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("m.txt"), b"m\n").expect("file");
    git(repo.as_path(), &["add", "--", "m.txt"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=main work"],
    );
    let oid: String = git_text(repo.as_path(), &["rev-parse", "feature"]);
    let line: String =
        describe_merge_source("feature", "refs/heads/feature", oid.as_str()).expect("branch");
    let mut context = git_context();
    context.global_prefix = vec!["-C".into(), repo.clone().into_os_string()];
    let message: Vec<u8> = default_merge_message(&context, line.as_str(), None).expect("message");
    // The shortlog lists commits the branch does not yet contain, so it is read before the merge.
    let shortlog: Vec<u8> =
        default_merge_message(&context, line.as_str(), Some(true)).expect("message with log");
    assert!(
        String::from_utf8_lossy(&shortlog).contains("feature work"),
        "{shortlog:?}"
    );
    git(repo.as_path(), &["merge", "--no-edit", "feature"]);
    let native: String = git_text(repo.as_path(), &["log", "-1", "--format=%B"]);
    assert_eq!(String::from_utf8(message).expect("text"), native);
    remove(parent.as_path());
}

/// Cleanup strips trailing space,
/// collapses blank lines and ends in one line feed.
#[test]
fn cleanup_matches_a_commit_that_opens_no_editor() {
    let context = git_context();
    let cleaned: Vec<u8> =
        clean_message(&context, b"\n\nsubject  \n\n\n\nbody\t\n\n\n").expect("cleaned");
    assert_eq!(cleaned, b"subject\n\nbody\n".to_vec());
    assert_eq!(
        clean_message(&context, b"one").expect("cleaned"),
        b"one\n".to_vec()
    );
}

/// Only the lines of `FETCH_HEAD` with two tabs after a full name are heads to merge,
/// as `handle_fetch_head` reads them.
#[test]
fn only_the_for_merge_lines_of_fetch_head_are_heads() {
    let merged: String = "a".repeat(40);
    let other: String = "b".repeat(40);
    let wide: String = "c".repeat(64);
    let text: String = format!(
        "{merged}\t\tbranch 'main' of /remote\n{other}\tnot-for-merge\tbranch 'side' of /remote\n{wide}\t\tbranch 'wide' of /remote\nnot a name\t\tx\n"
    );
    assert_eq!(
        fetch_head_merge_heads(text.as_str()),
        vec![merged, wide],
        "40 and 64 digit names, for-merge lines only"
    );
    assert_eq!(
        fetch_head_merge_heads(""),
        Vec::<String>::new(),
        "an empty file lists nothing"
    );
}
