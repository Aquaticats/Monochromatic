//! Controls for the refusal of a worktree whose commit or tree is really missing from the object store:
//! it names the object.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;

/// The reason of the refusal once the loose file of `revision` is gone.
fn refusal_without(
    fixture_name: &str,
    revision: &str,
) -> (String, String) {
    let root = fixture(fixture_name);
    let repo = repository(root.as_path(), "repo");
    let hex: String = git_text(repo.as_path(), &["rev-parse", revision]);
    let git_dir = repo.join(".git");
    std::fs::remove_file(git_dir.join("objects").join(&hex[..2]).join(&hex[2..])).expect("remove");
    let reason: String = match read_state(git_dir.as_path(), git_dir.as_path()) {
        Ok(_) => String::new(),
        Err(refusal) => refusal.reason,
    };
    remove(root.as_path());
    return (reason, hex);
}

/// A tree that is gone is named,
/// with the command that checks the store.
#[test]
fn a_missing_tree_is_named() {
    let (reason, hex) = refusal_without("clean-missing-tree", "HEAD^{tree}");
    assert!(
        reason.starts_with("the tree of HEAD is unreadable: object "),
        "{reason}"
    );
    assert!(
        reason.contains(&hex) && reason.contains("`git fsck`"),
        "{reason}"
    );
}

/// So is a commit that is gone.
#[test]
fn a_missing_commit_is_named() {
    let (reason, hex) = refusal_without("clean-missing-commit", "HEAD");
    assert!(
        reason.starts_with("the commit of HEAD is unreadable: object "),
        "{reason}"
    );
    assert!(reason.contains(&hex), "{reason}");
}
