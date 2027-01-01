//! What:
//!  Controls of which checkout is named for a branch.
//! Why:
//!  The answer decides what a landed worktree's ignored files are compared with,
//!  so a checkout that holds no files,
//!  or the worktree being judged,
//!  is never the answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(checkoutOfBranch(context, common, 'main', worktree)).toBe(repo);
//! ```

/// What:
///  `checkout_of_branch` is the function under test,
///  from the module this file belongs to.
/// Why:
///  The controls call it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkoutOfBranch } from './worktree_removal_the_checkout_of_a_branch';
/// ```
use super::checkout_of_branch;
/// What:
///  `fixture` makes a throwaway folder,
///  `repository` a repository in it,
///  `git` runs real Git there,
///  and `git_context` says how to start it.
/// Why:
///  Each control arranges its own checkouts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture, repository, git, gitContext } from './git_fixtures';
/// ```
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    fixture,
    fixture_git_commands::with_no_account_setting::git,
    fixture_repository_makers::repository,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
/// What:
///  `remove` deletes a throwaway folder.
/// Why:
///  A control leaves nothing behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remove } from './disposable_test_folders';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
/// What:
///  `PathBuf` is an owned filesystem path.
/// Why:
///  The controls keep the folders they made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// The main checkout wins,
/// a linked checkout is found by its branch,
/// and a branch nobody has,
/// the judged worktree and a deleted folder are no answer.
#[test]
fn the_checkout_of_a_branch_is_a_standing_folder_other_than_the_judged_one() {
    let root: PathBuf = fixture("checkout-of-a-branch");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("first.txt"), b"first\n").expect("a file");
    git(repo.as_path(), &["add", "--", "first.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=first"]);
    git(repo.as_path(), &["branch", "-M", "main"]);
    let topic: PathBuf = root.join("topic");
    let text: &str = topic.to_str().expect("a fixture path is text");
    git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", text],
    );
    // What: `canonicalize` resolves links, which is how Git prints a folder.
    // Why:  the answers are compared as paths.
    let main: PathBuf = std::fs::canonicalize(repo.as_path()).expect("canonical");
    let linked: PathBuf = std::fs::canonicalize(topic.as_path()).expect("canonical");
    let common: PathBuf = main.join(".git");
    let context = git_context();
    let of = |branch: &str, leaving_out: &PathBuf| -> Option<PathBuf> {
        return checkout_of_branch(&context, common.as_path(), branch, leaving_out.as_path())
            .expect("Git lists the worktrees");
    };
    assert_eq!(of("main", &linked), Some(main.clone()), "the main checkout");
    assert_eq!(
        of("topic", &main),
        Some(linked.clone()),
        "a linked checkout"
    );
    assert_eq!(
        of("topic", &linked),
        None,
        "the judged worktree is no place to compare with"
    );
    assert_eq!(of("mai", &linked), None, "a name is matched whole");
    std::fs::remove_dir_all(linked.as_path()).expect("the folder goes and its registration stays");
    assert_eq!(
        of("topic", &main),
        None,
        "a folder that is gone holds no files"
    );
    remove(root.as_path());
}
