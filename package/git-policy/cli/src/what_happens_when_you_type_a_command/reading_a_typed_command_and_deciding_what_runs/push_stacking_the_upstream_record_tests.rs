//! Controls for what a bare push with `push.autoSetupRemote` asks Git to record as upstream,
//! each compared with what Git itself records for the same push in the same repository.

use super::*;
/// A folder of its own for one control.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
/// Plain Git with no setting of the account.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::Path;

/// The branch every control pushes for the first time.
const BRANCH: &str = "fresh";

/// The settings of `repo` as Git lists them,
/// with the spelling Git gives each key.
fn listed_settings(repo: &Path) -> ConfigSnapshot {
    let listing = git(repo, &["config", "--list", "-z", "--show-scope", "--local"]);
    return ConfigSnapshot::parse(listing.stdout.as_slice(), true).expect("Git's listing parses");
}

/// Whether the request names the branch,
/// and whether Git gave the branch an upstream when the push ran.
fn asked_and_recorded(
    name: &str,
    settings: &[(&str, &str)],
) -> (bool, bool) {
    let root = fixture(name);
    let repo = root.join("repo");
    git(&root, &["init", "--bare", "--quiet", "origin.git"]);
    git(&root, &["init", "--bare", "--quiet", "other.git"]);
    git(
        &root,
        &["init", "--quiet", "--initial-branch", BRANCH, "repo"],
    );
    git(&repo, &["remote", "add", "origin", "../origin.git"]);
    git(&repo, &["remote", "add", "other", "../other.git"]);
    git(&repo, &["config", "user.email", "cli-git@example.invalid"]);
    git(&repo, &["config", "user.name", "upstream record test"]);
    git(&repo, &["config", "push.autoSetupRemote", "true"]);
    for (key, value) in settings {
        git(&repo, &["config", key, value]);
    }
    git(
        &repo,
        &["commit", "--quiet", "--allow-empty", "--message", "first"],
    );
    let configured = ConfiguredPush {
        sets_up_upstream: true,
        ..ConfiguredPush::default()
    };
    let request = upstream_request(&[], configured, Some(&listed_settings(&repo)), Some(BRANCH));
    git(&repo, &["push", "--quiet"]);
    let recorded: bool = branch_has_merge(&listed_settings(&repo), BRANCH);
    remove(&root);
    return (request.auto_branch.is_some(), recorded);
}

/// A first push with no other setting gets an upstream.
#[test]
fn a_first_push_asks_for_the_upstream_git_records() {
    assert_eq!(asked_and_recorded("upstream-plain", &[]), (true, true));
}

/// A push to another remote gets one too,
/// as long as that remote names no refspecs.
#[test]
fn a_push_to_the_default_push_remote_asks_for_the_upstream_git_records() {
    assert_eq!(
        asked_and_recorded("upstream-push-default", &[("remote.pushDefault", "other")]),
        (true, true)
    );
}

/// Git records none when `remote.pushDefault` names a remote with push refspecs of its own.
#[test]
fn refspecs_of_the_default_push_remote_leave_the_branch_without_an_upstream() {
    assert_eq!(
        asked_and_recorded(
            "upstream-push-default-refspecs",
            &[
                ("remote.pushDefault", "other"),
                ("remote.other.push", "refs/heads/fresh"),
            ]
        ),
        (false, false)
    );
}

/// The same for a remote only this branch pushes to.
#[test]
fn refspecs_of_the_push_remote_of_the_branch_leave_it_without_an_upstream() {
    assert_eq!(
        asked_and_recorded(
            "upstream-push-remote-refspecs",
            &[
                ("branch.fresh.pushRemote", "other"),
                ("remote.other.push", "refs/heads/fresh"),
            ]
        ),
        (false, false)
    );
}
