//! The control of the landed sweep's candidates where the ref store is moved to a path.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use std::path::PathBuf;

/// The commit `main` names.
fn head(repo: &Path) -> String {
    return String::from_utf8_lossy(git_output(repo, &["rev-parse", "HEAD"]).stdout.as_slice())
        .trim()
        .to_owned();
}

/// A merged branch is a candidate,
/// and is not one where the reflogs under the common directory are not Git's.
#[test]
fn no_worktree_is_taken_where_the_ref_store_is_moved_to_a_path() {
    let root: PathBuf = fixture("landed-moved-ref-store");
    let repo: PathBuf = repository(root.as_path(), "repo");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=base"],
    );
    git(repo.as_path(), &["switch", "--quiet", "--create", "topic"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=work"],
    );
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    let before: String = head(repo.as_path());
    git(
        repo.as_path(),
        &["merge", "--quiet", "--no-ff", "--no-edit", "topic"],
    );
    let now: String = head(repo.as_path());
    let common: PathBuf = repo.join(".git");
    let found = || {
        let context = git_context();
        let lineage = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_which_was_made_from_which::Lineage::read(
            &context,
            common.as_path(),
        );
        return candidates_landed_by_merge(
            &context,
            repo.as_path(),
            common.as_path(),
            before.as_str(),
            now.as_str(),
            "main",
            &lineage,
        )
        .expect("the branches are read")
        .len();
    };
    assert_eq!(found(), 1, "the merged branch is a candidate");
    let moved: String = format!("files://{}", common.display());
    git(
        repo.as_path(),
        &["config", "core.repositoryformatversion", "1"],
    );
    git(
        repo.as_path(),
        &["config", "extensions.refStorage", moved.as_str()],
    );
    assert_eq!(found(), 0);
}
