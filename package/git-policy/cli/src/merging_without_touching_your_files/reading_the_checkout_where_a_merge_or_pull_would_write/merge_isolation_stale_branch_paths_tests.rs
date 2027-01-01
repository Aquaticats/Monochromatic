//! Controls for the read of the files a person set back to an earlier commit of the branch.
//! Each control runs real Git in a disposable repository.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use std::path::PathBuf;

/// What:
///  A path the branch does not hold is no path that was set back,
///  also when an earlier commit held the bytes the disk holds,
///  while a tracked file with earlier bytes is one.
/// Why:
///  Git walks the whole history of the branch for each path this read asks about,
///  and a merge may write over a thousand untracked files.
///  The tracked file shows that the read finds what it looks for in this repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(staleBranchPaths(git, repo, head, ['gone.txt', 'kept.txt']).map((s) => s.path)).toEqual(['kept.txt']);
/// ```
#[test]
fn a_path_the_branch_does_not_hold_asks_no_history() {
    let parent: PathBuf = fixture("merge-stale-paths-not-in-the-branch");
    let repo: PathBuf = repository(parent.as_path(), "repo");
    let names: [&str; 2] = ["gone.txt", "kept.txt"];
    for name in names {
        std::fs::write(repo.join(name), b"earlier\n").expect("the first content");
    }
    git(repo.as_path(), &["add", "--", "gone.txt", "kept.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=earlier"]);
    git(repo.as_path(), &["rm", "--quiet", "--", "gone.txt"]);
    std::fs::write(repo.join("kept.txt"), b"later\n").expect("the second content");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=later"],
    );
    for name in names {
        std::fs::write(repo.join(name), b"earlier\n").expect("the content set back");
    }
    let head: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let candidates: Vec<Vec<u8>> = names
        .iter()
        .map(|name| return name.as_bytes().to_vec())
        .collect();
    let stale: Vec<StalePath> = stale_branch_paths(
        &git_context(),
        repo.as_path(),
        head.trim(),
        candidates.as_slice(),
    )
    .expect("the read answers");
    let found: Vec<&[u8]> = stale.iter().map(|one| return one.path.as_slice()).collect();
    assert_eq!(found, [b"kept.txt".as_slice()]);
    remove(parent.as_path());
}
