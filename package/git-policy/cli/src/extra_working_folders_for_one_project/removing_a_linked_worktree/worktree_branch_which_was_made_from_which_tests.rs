//! What:
//!  The judgment of which branch a merge landed work on,
//!  over repositories real Git made,
//!  so every reflog line is one Git wrote.
//! Why:
//!  A wrong "landed" removes a worktree in use (issue 7271).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(Lineage.read(context, common).landed('refs/heads/topic', 'refs/heads/base')).toBe(true);
//! ```

/// What:
///  The judgment this file tests.
///  `super::` is the file this test module belongs to.
/// Why:
///  Every control asks it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Lineage } from './worktree_branch_which_was_made_from_which';
/// ```
use super::Lineage;
/// What:
///  `fixture` makes one empty folder for one control,
///  `git_context` names the real Git for the code under test.
/// Why:
///  Each control gets a repository of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture, gitContext } from './git_fixtures';
/// ```
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    fixture,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
/// What:
///  `git` runs real Git with no account setting and fails the test when Git fails.
/// Why:
///  The arrangements are made with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { git } from './git_fixtures';
/// ```
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
/// What:
///  `repository` makes a repository whose first branch is `main`.
/// Why:
///  Every control begins there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repository } from './git_fixtures';
/// ```
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
/// What:
///  `remove` deletes a control's folder.
/// Why:
///  Nothing is left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rmSync } from 'node:fs';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
/// What:
///  `PathBuf` is an owned filesystem path.
/// Why:
///  Each control keeps its folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// What:
///  A repository on `main` with one commit,
///  and its folders.
/// Why:
///  Every control makes its branches in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Made = { root: string; main: string };
/// ```
struct Made {
    /// The control's folder.
    root: PathBuf,
    /// The main checkout.
    main: PathBuf,
}

/// Run one Git command in the main checkout.
fn run(
    made: &Made,
    arguments: &[&str],
) {
    // What: `&made.main` lends the folder; `as_path` views the owned path as a borrowed one.
    // Why:  Git starts there.
    git(made.main.as_path(), arguments);
}

/// Make the repository,
/// which holds one commit.
fn made(label: &str) -> Made {
    let root: PathBuf = fixture(label);
    let main: PathBuf = repository(root.as_path(), "main");
    // What: `return` hands the record to the caller.
    // Why:  the control keeps it.
    return Made {
        root,
        main,
    };
}

/// Whether a merge that brought `merged` into `receiving` landed it,
/// by short names.
fn landed(
    made: &Made,
    merged: &str,
    receiving: &str,
) -> bool {
    // What: `join` appends the Git folder's name; `format!` builds the full reference names.
    // Why:  the judgment reads the common directory and takes full names.
    let common: PathBuf = made.main.join(".git");
    let context = git_context();
    return Lineage::read(&context, common.as_path()).landed(
        format!("refs/heads/{merged}").as_str(),
        format!("refs/heads/{receiving}").as_str(),
    );
}

#[test]
fn two_branches_made_from_one_commit_of_main_land_only_on_main() {
    let made: Made = made("lineage-siblings");
    run(&made, &["branch", "integration", "main"]);
    run(&made, &["branch", "topic", "main"]);
    assert!(
        !landed(&made, "topic", "integration"),
        "nothing says topic was made for integration"
    );
    assert!(!landed(&made, "integration", "topic"), "nor the other way");
    assert!(landed(&made, "integration", "main"), "work landed on main");
    assert!(landed(&made, "topic", "main"), "work landed on main");
    assert!(
        !landed(&made, "main", "integration"),
        "main never lands anywhere"
    );
    remove(made.root.as_path());
}

#[test]
fn a_branch_made_from_a_base_without_a_commit_of_its_own_still_counts_for_it() {
    let made: Made = made("lineage-empty-base");
    run(&made, &["branch", "integration", "main"]);
    run(&made, &["branch", "topic", "integration"]);
    assert!(
        landed(&made, "topic", "integration"),
        "topic was made for integration"
    );
    assert!(
        !landed(&made, "integration", "topic"),
        "the base only brings topic up to date"
    );
    remove(made.root.as_path());
}

#[test]
fn a_chain_of_branches_keeps_every_base_and_lands_every_branch_made_from_one() {
    let made: Made = made("lineage-chain");
    run(&made, &["branch", "a", "main"]);
    run(&made, &["branch", "b", "heads/a"]);
    run(&made, &["branch", "c", "refs/heads/b"]);
    assert!(!landed(&made, "a", "c"), "c was made from a through b");
    assert!(!landed(&made, "b", "c"), "c was made from b");
    assert!(landed(&made, "c", "a"), "c was made for a through b");
    assert!(landed(&made, "b", "a"), "b was made for a");
    remove(made.root.as_path());
}

#[test]
fn a_start_point_that_names_no_branch_keeps_the_worktree_away_from_main() {
    let made: Made = made("lineage-unnamed-start");
    run(&made, &["branch", "integration", "main"]);
    run(&made, &["switch", "--quiet", "integration"]);
    // `git switch -c` without a start point writes `Created from HEAD`.
    run(&made, &["switch", "--quiet", "--create", "from-head"]);
    run(&made, &["switch", "--quiet", "main"]);
    run(&made, &["branch", "from-commit", "integration^{commit}"]);
    run(&made, &["branch", "expired", "integration"]);
    // What: `.expect(..)` stops the test if the file could not be removed.
    // Why:  it is a branch whose reflog Git no longer keeps.
    std::fs::remove_file(made.main.join(".git/logs/refs/heads/expired")).expect("the reflog");
    // What: `for` walks a fixed list.
    // Why:  the three cannot be told apart from a branch made elsewhere.
    for branch in ["from-head", "from-commit", "expired"] {
        assert!(
            !landed(&made, branch, "integration"),
            "{branch} may not be made for it"
        );
        assert!(
            !landed(&made, "integration", branch),
            "{branch} may be made from it"
        );
        assert!(
            landed(&made, branch, "main"),
            "{branch}'s work landed on main"
        );
    }
    remove(made.root.as_path());
}

#[test]
fn a_main_checkout_parked_on_a_task_branch_does_not_make_it_the_main_branch() {
    let made: Made = made("lineage-parked");
    run(&made, &["branch", "integration", "main"]);
    run(&made, &["branch", "sibling", "main"]);
    run(&made, &["branch", "from-commit", "integration^{commit}"]);
    run(&made, &["switch", "--quiet", "from-commit"]);
    assert!(
        !landed(&made, "integration", "from-commit"),
        "from-commit may be made from integration, and was"
    );
    assert!(
        !landed(&made, "sibling", "from-commit"),
        "it is not the main branch"
    );
    remove(made.root.as_path());
}

#[test]
fn a_main_branch_made_from_its_remote_copy_stays_the_main_branch() {
    let made: Made = made("lineage-from-remote");
    run(&made, &["update-ref", "refs/remotes/origin/trunk", "HEAD"]);
    run(&made, &["branch", "--no-track", "trunk", "origin/trunk"]);
    run(&made, &["switch", "--quiet", "trunk"]);
    run(&made, &["branch", "topic", "main"]);
    assert!(landed(&made, "topic", "trunk"), "trunk is the main branch");
    assert!(!landed(&made, "trunk", "topic"), "and lands nowhere");
    remove(made.root.as_path());
}

#[test]
fn a_detached_main_checkout_leaves_only_the_named_start_points() {
    let made: Made = made("lineage-detached");
    run(&made, &["branch", "integration", "main"]);
    run(&made, &["branch", "topic", "integration"]);
    run(&made, &["branch", "sibling", "main"]);
    run(&made, &["switch", "--quiet", "--detach"]);
    assert!(
        landed(&made, "topic", "integration"),
        "the start point still says it"
    );
    assert!(
        !landed(&made, "sibling", "integration"),
        "and nothing else does"
    );
    remove(made.root.as_path());
}

#[test]
fn start_points_that_name_each_other_end_the_walk() {
    let made: Made = made("lineage-ring");
    run(&made, &["branch", "second", "main"]);
    run(&made, &["branch", "first", "second"]);
    // A name used again: `second` is deleted and made from `first`.
    run(
        &made,
        &["branch", "--quiet", "--delete", "--force", "second"],
    );
    run(&made, &["branch", "second", "first"]);
    run(&made, &["branch", "other", "main"]);
    assert!(
        !landed(&made, "other", "first"),
        "the walk ends and finds nothing"
    );
    assert!(
        !landed(&made, "first", "second"),
        "a ring proves no direction"
    );
    remove(made.root.as_path());
}
