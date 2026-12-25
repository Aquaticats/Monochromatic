//! What:
//!  Controls on the built program for an `index.lock` that stands before a command begins:
//!  an empty one that nothing holds is removed and the command goes on,
//!  and one with content,
//!  one a process holds open and one beside a PID file are left as they are.
//! Why:
//!  Before issue 7289 only a landing commit asked whether such a lock was dead:
//!  a merge saved itself behind it,
//!  and a `git add` ended with Git's "Unable to create".
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('a lock that stands before a command', () => { /* merge, add, and the locks left alone */ });
//! ```

/// The helpers that run the built program in a commit fixture.
use super::commit::{
    git_text,
    remove_settled,
    run_commit,
};
/// A repository whose two branches diverged,
/// with the readers of what a merge leaves.
use super::merge_isolation::{
    diverged,
    records_in,
    stage_unrelated_work,
};
/// A process that holds the lock open,
/// seen by the same scan the program makes.
use super::merge_never_fails::hold_the_index_open_until_the_scan_sees_it;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use std::path::{
    Path,
    PathBuf,
};

/// The words of the line that says a lock was removed.
const REMOVED: &str = "removed the empty index lock";

/// What:
///  How many parents `HEAD` has.
/// Why:
///  Two parents is a merge commit that landed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const headParents = () => git(['rev-list', '--parents', '-n', '1', 'HEAD']).split(' ').length - 1;
/// ```
fn parents_of_head(
    fixture: &Fixture,
    repo: &Path,
) -> usize {
    return git_text(fixture, repo, &["rev-list", "--parents", "-n", "1", "HEAD"])
        .split_whitespace()
        .count()
        - 1;
}

/// A merge lands through an empty lock that nothing holds,
/// with and without staged work beside it.
#[test]
fn a_merge_removes_a_dead_empty_lock_and_lands() {
    for staged in [false, true] {
        let fixture: Fixture = fixture(format!("dead-lock-merge-{staged}").as_str());
        let repo: PathBuf = diverged(&fixture, "repo");
        if staged {
            stage_unrelated_work(&fixture, repo.as_path());
        }
        let lock: PathBuf = repo.join(".git/index.lock");
        std::fs::write(&lock, b"").expect("the lock a killed Git left");
        let merged = run_commit(&fixture, repo.as_path(), &["merge", "--no-edit", "feature"]);
        let said: String = String::from_utf8_lossy(&merged.stderr).into_owned();
        assert_eq!(merged.code, Some(0), "staged={staged}: {said}");
        assert!(said.contains(REMOVED), "the removal is told: {said}");
        assert!(!lock.exists(), "staged={staged}: the lock is gone");
        assert_eq!(
            parents_of_head(&fixture, repo.as_path()),
            2,
            "staged={staged}: the merge landed: {said}"
        );
        assert_eq!(
            records_in(
                repo.join(".git/monochromatic-git-policy-cli-merges")
                    .as_path()
            ),
            Vec::<PathBuf>::new(),
            "staged={staged}: nothing is saved for later"
        );
        remove_settled(&fixture);
    }
}

/// `git add` stages its path through an empty lock that nothing holds.
#[test]
fn an_add_removes_a_dead_empty_lock_and_stages() {
    let fixture: Fixture = fixture("dead-lock-add");
    let repo: PathBuf = diverged(&fixture, "repo");
    std::fs::write(repo.join("added.txt"), b"added\n").expect("a file to add");
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(&lock, b"").expect("the lock a killed Git left");
    let added = run_commit(&fixture, repo.as_path(), &["add", "--", "added.txt"]);
    let said: String = String::from_utf8_lossy(&added.stderr).into_owned();
    assert_eq!(added.code, Some(0), "{said}");
    assert!(said.contains(REMOVED), "the removal is told: {said}");
    assert!(!lock.exists(), "the lock is gone");
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["diff", "--cached", "--name-only"]
        ),
        "added.txt\n"
    );
    remove_settled(&fixture);
}

/// A lock with content,
/// an empty lock a process holds open,
/// and an empty lock beside a PID file of a number this process table does not have (which is also what a Git of
/// another PID namespace looks like) keep their place,
/// and `git add` ends with Git's refusal.
#[test]
fn an_add_leaves_every_lock_the_proof_does_not_cover() {
    for kind in ["content", "held", "pid-file"] {
        let fixture: Fixture = fixture(format!("kept-lock-add-{kind}").as_str());
        let repo: PathBuf = diverged(&fixture, "repo");
        std::fs::write(repo.join("added.txt"), b"added\n").expect("a file to add");
        let lock: PathBuf = repo.join(".git/index.lock");
        let content: &[u8] = if kind == "content" { b"an index" } else { b"" };
        std::fs::write(&lock, content).expect("the lock");
        if kind == "pid-file" {
            std::fs::write(repo.join(".git/index~pid.lock"), b"pid 4294967\n").expect("a PID file");
        }
        let holder: Option<std::process::Child> = (kind == "held")
            .then(|| return hold_the_index_open_until_the_scan_sees_it(lock.as_path()));
        let added = run_commit(&fixture, repo.as_path(), &["add", "--", "added.txt"]);
        if let Some(mut running) = holder {
            // The test process's owner reaps it; an unbounded wait here would be one more wait to bound.
            running.kill().expect("the holder ends");
        }
        let said: String = String::from_utf8_lossy(&added.stderr).into_owned();
        assert_eq!(added.code, Some(128), "{kind}: {said}");
        assert!(!said.contains(REMOVED), "{kind}: {said}");
        assert_eq!(
            std::fs::read(&lock).expect("the lock still stands"),
            content,
            "{kind}"
        );
        remove_settled(&fixture);
    }
}
