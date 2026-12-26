//! What:
//!  A `git pull` that merges through the built executable,
//!  with another session's staged work kept and equal to native Git's pull.
//! Why:
//!  The pull controls are split by what they cover so each file stays inside the package's code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // pull_isolation split by part.
//! ```

use super::super::commit::{
    git_text,
    remove_settled,
    wrapped_commit,
};
use super::super::merge_isolation::{
    copy_of,
    diverged,
    snapshot,
    stage_unrelated_work,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_native_git_command::direct;
use crate::support_observation::{
    Observed,
    observe,
    without_wait_notices,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use std::path::{
    Path,
    PathBuf,
};

/// A repository whose `main` follows a bare remote that holds the `feature` history as its `main`,
/// so a pull merges.
pub(super) fn diverged_with_remote(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = diverged(fixture, "dirty");
    let remote: PathBuf = fixture.root.join("remote.git");
    git(
        fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            "remote.git",
        ],
    );
    git(
        fixture,
        repo.as_path(),
        &["remote", "add", "origin", remote.to_str().expect("UTF-8")],
    );
    git(
        fixture,
        repo.as_path(),
        &["push", "--quiet", "origin", "feature:main"],
    );
    git(
        fixture,
        repo.as_path(),
        &["config", "branch.main.remote", "origin"],
    );
    git(
        fixture,
        repo.as_path(),
        &["config", "branch.main.merge", "refs/heads/main"],
    );
    return repo;
}

/// Run a wrapped command to its end,
/// without the wait notices a slow step may print.
pub(super) fn run(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) -> Observed {
    let observed: Observed = observe(&mut wrapped_commit(fixture, repo, arguments), b"");
    return Observed {
        stderr: without_wait_notices(observed.stderr.as_slice()),
        ..observed
    };
}

/// Run native Git directly,
/// the oracle on a clean copy.
pub(super) fn native(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) -> Observed {
    return observe(direct(fixture).current_dir(repo).args(arguments), b"");
}

/// The parts of a merge commit that must equal native Git's:
/// tree,
/// both parents,
/// message,
/// author and committer names.
pub(super) fn commit_shape(
    fixture: &Fixture,
    repo: &Path,
) -> Vec<String> {
    return vec![
        git_text(fixture, repo, &["rev-parse", "HEAD^{tree}"]),
        git_text(fixture, repo, &["rev-parse", "HEAD^1"]),
        git_text(fixture, repo, &["rev-parse", "HEAD^2"]),
        git_text(
            fixture,
            repo,
            &["log", "-1", "--format=%an <%ae>|%cn <%ce>|%B"],
        ),
    ];
}

/// What the commit at `HEAD` holds apart from the time it was made:
/// its tree,
/// how many parents it has,
/// and its words and names.
/// Two pulls made in different seconds make commits that differ in name only.
pub(super) fn head_shape(
    fixture: &Fixture,
    repo: &Path,
) -> Vec<String> {
    return vec![
        git_text(fixture, repo, &["rev-parse", "HEAD^{tree}"]),
        git_text(fixture, repo, &["log", "-1", "--format=%P"])
            .split_whitespace()
            .count()
            .to_string(),
        git_text(
            fixture,
            repo,
            &["log", "-1", "--format=%an <%ae>|%cn <%ce>|%B"],
        ),
    ];
}

/// A pull that merges over another session's staged work is completed,
/// leaves that work as it was,
/// and equals native Git's pull on a clean copy in tree,
/// parents,
/// message and words.
#[test]
fn a_pull_that_merges_is_completed_over_staged_work_and_equals_native_gits() {
    let fixture: Fixture = fixture("pull-isolated-oracle");
    let dirty: PathBuf = diverged_with_remote(&fixture);
    let clean: PathBuf = copy_of(&fixture, dirty.as_path(), "clean");
    stage_unrelated_work(&fixture, dirty.as_path());
    let staged: Vec<String> = git_text(
        &fixture,
        dirty.as_path(),
        &["diff", "--cached", "--name-status"],
    )
    .lines()
    .map(String::from)
    .collect();
    let arguments: [&str; 3] = ["pull", "--no-rebase", "--no-edit"];
    let theirs: Observed = native(&fixture, clean.as_path(), &arguments);
    assert_eq!(
        theirs.code,
        Some(0),
        "native Git pulls into the clean copy: {}",
        String::from_utf8_lossy(&theirs.stderr)
    );
    let ours: Observed = run(&fixture, dirty.as_path(), &arguments);
    assert_eq!(
        ours.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&ours.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&ours.stdout),
        String::from_utf8_lossy(&theirs.stdout),
        "output"
    );
    assert_eq!(
        String::from_utf8_lossy(&ours.stderr),
        String::from_utf8_lossy(&theirs.stderr),
        "diagnostics"
    );
    assert_eq!(
        commit_shape(&fixture, dirty.as_path()),
        commit_shape(&fixture, clean.as_path())
    );
    let after: Vec<String> = git_text(
        &fixture,
        dirty.as_path(),
        &["diff", "--cached", "--name-status", "HEAD"],
    )
    .lines()
    .map(String::from)
    .collect();
    assert_eq!(
        after, staged,
        "the other session's staged work is still staged and nothing else is"
    );
    assert!(
        !snapshot(&fixture, dirty.as_path()).status.is_empty(),
        "the staged work is still there"
    );
    remove_settled(&fixture);
}

/// The same pull into a clean index,
/// which the isolated merge completes since it completes a clean-index merge,
/// equals native Git's.
#[test]
fn a_pull_into_a_clean_index_equals_native_gits() {
    let fixture: Fixture = fixture("pull-isolated-clean");
    let ours_repo: PathBuf = diverged_with_remote(&fixture);
    let theirs_repo: PathBuf = copy_of(&fixture, ours_repo.as_path(), "clean");
    let arguments: [&str; 3] = ["pull", "--no-rebase", "--no-edit"];
    let theirs: Observed = native(&fixture, theirs_repo.as_path(), &arguments);
    let ours: Observed = run(&fixture, ours_repo.as_path(), &arguments);
    assert_eq!(
        (ours.code, theirs.code),
        (Some(0), Some(0)),
        "{}",
        String::from_utf8_lossy(&ours.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&ours.stdout),
        String::from_utf8_lossy(&theirs.stdout),
        "output"
    );
    assert_eq!(
        String::from_utf8_lossy(&ours.stderr),
        String::from_utf8_lossy(&theirs.stderr),
        "diagnostics"
    );
    assert_eq!(
        commit_shape(&fixture, ours_repo.as_path()),
        commit_shape(&fixture, theirs_repo.as_path())
    );
    remove_settled(&fixture);
}

/// The rebase-setting and native-git pull controls.
#[path = "binary_pull_rebase_and_native_tests.rs"]
mod rebase_and_native;

/// The fetch,
/// measurement and lock pull controls.
#[path = "binary_pull_fetch_and_measure_tests.rs"]
mod fetch_and_measure;

/// The pull behind a held commit and the dead index lock.
#[path = "binary_pull_behind_held_tests.rs"]
mod behind_held;

/// The finisher stopped between its look and its landing.
#[path = "binary_pull_finisher_marker_tests.rs"]
mod finisher_marker;
