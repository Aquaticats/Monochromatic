//! What:
//!  A `git merge` saved because another program holds `index.lock`,
//!  whose target branch another commit moves before the lock is free,
//!  run through the built executable.
//! Why:
//!  A target that moves while a merge waits is the ordinary case where many sessions commit,
//!  so the saved merge is made again on the target as it stands,
//!  and where it cannot be,
//!  the worktree of the merged branch hears of it
//!  (issue 7290).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! lock(); await wrapped(['merge', 'feature']); unlock(); commitOnMain(); await wrapped(['status']); expect(landed()).toBe(true);
//! ```

/// What:
///  The controls' shared commit helpers:
///  one Git answer as text,
///  the end of a fixture and a bounded wrapped command.
/// Why:
///  Every test here runs the built program and reads what Git holds afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gitText, removeSettled, runCommit } from './binary_commit_tests';
/// ```
use super::commit::{
    git_text,
    remove_settled,
    run_commit,
};
/// What:
///  The repository whose `main` and `feature` diverged,
///  and the listing of merge records.
/// Why:
///  These tests start from the merge the other saved-merge tests start from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { diverged, recordsIn } from './binary_merge_isolation_tests';
/// ```
use super::merge_isolation::{
    diverged,
    records_in,
};
/// What:
///  A disposable fixture folder under the test root.
/// Why:
///  Each test has a repository of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture } from './support_fixture_directories';
/// ```
use crate::support_fixture_directories::fixture;
/// What:
///  The type of that fixture.
/// Why:
///  The helpers here take it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Fixture } from './support_fixture_service';
/// ```
use crate::support_fixture_service::Fixture;
/// What:
///  What a command answered:
///  its status and its two streams.
/// Why:
///  The tests read what was said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Observed } from './support_observation';
/// ```
use crate::support_observation::Observed;
/// What:
///  The real Git on a fixture repository.
/// Why:
///  The moves of the target are another program's,
///  which the wrapper takes no part in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { git } from './support_running_a_command_and_reading_the_answer';
/// ```
use crate::support_running_a_command_and_reading_the_answer::git;
/// What:
///  Borrowed and owned filesystem paths.
/// Why:
///  The repository and its second worktree are folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One wrapped command in one folder,
///  as the text it wrote to standard error,
///  after it ended with status 0.
/// Why:
///  Every command of these tests succeeds,
///  and what it said is what the tests judge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = async (directory, args) => (await runCommit(directory, args)).stderr;
/// ```
fn said(
    fixture: &Fixture,
    directory: &Path,
    arguments: &[&str],
) -> String {
    let observed: Observed = run_commit(fixture, directory, arguments);
    let text: String = String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
    assert_eq!(observed.code, Some(0), "{arguments:?} exits 0: {text}");
    return text;
}

/// What:
///  One Git answer without its line break.
/// Why:
///  Object names are compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = (repo, args) => gitText(repo, args).trim();
/// ```
fn answer(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) -> String {
    return git_text(fixture, repo, arguments).trim().to_owned();
}

/// What:
///  Save a merge of `feature` behind a held `index.lock`.
/// Why:
///  Every test here starts from that save.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write('.git/index.lock', ''); await wrapped(['merge', '--no-ff', '--no-edit', 'feature']);
/// ```
fn save_behind_a_held_lock(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    std::fs::write(repo.join(".git/index.lock"), b"").expect("an empty index.lock");
    let text: String = said(fixture, repo, &["merge", "--no-ff", "--no-edit", "feature"]);
    assert_eq!(records_of(repo).len(), 1, "the merge is saved: {text}");
    return text;
}

/// What:
///  Take the lock away.
/// Why:
///  The other program ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// unlinkSync('.git/index.lock');
/// ```
fn release_held_lock(repo: &Path) {
    std::fs::remove_file(repo.join(".git/index.lock")).expect("the held lock goes");
}

/// What:
///  Commit one file on the branch checked out,
///  with the real Git.
/// Why:
///  This is the other session's commit that moves the target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(name, text); git(['add', name]); git(['commit', '-m', name]);
/// ```
fn commit_of_another_session(
    fixture: &Fixture,
    repo: &Path,
    name: &str,
    text: &str,
) -> String {
    std::fs::write(repo.join(name), text).expect("the other session's file");
    git(fixture, repo, &["add", "--", name]);
    git(fixture, repo, &["commit", "--quiet", "--message=other", "--", name]);
    return answer(fixture, repo, &["rev-parse", "HEAD"]);
}

/// What:
///  The merge records of a repository's main worktree.
/// Why:
///  A record left is a merge still waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const records = readdirSync('.git/monochromatic-git-policy-cli-merges');
/// ```
fn records_of(repo: &Path) -> Vec<PathBuf> {
    return records_in(
        repo.join(".git/monochromatic-git-policy-cli-merges")
            .as_path(),
    );
}

/// What:
///  The side refs the wrapper keeps.
/// Why:
///  A landed merge leaves none and an unmade one leaves its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = git(['for-each-ref', 'refs/cli-git/kept']);
/// ```
fn kept_refs(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    return answer(
        fixture,
        repo,
        &["for-each-ref", "--format=%(refname)", "refs/cli-git/kept"],
    );
}

/// What:
///  Assert that `main` names a merge of `feature` onto the head the other session made.
/// Why:
///  "Made again onto the target as it stands" is exactly these two parents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parents('main')).toEqual([moved, feature]);
/// ```
fn assert_landed_on(
    fixture: &Fixture,
    repo: &Path,
    moved: &str,
    text: &str,
) {
    let feature: String = answer(fixture, repo, &["rev-parse", "feature"]);
    assert_eq!(
        answer(fixture, repo, &["log", "-1", "--format=%P", "main"]),
        format!("{moved} {feature}"),
        "the merge landed on the moved target: {text}"
    );
    assert_eq!(
        records_of(repo),
        Vec::<PathBuf>::new(),
        "no record is left: {text}"
    );
    assert_eq!(kept_refs(fixture, repo), "", "no side ref is left: {text}");
}

/// The next command after the lock is free makes the merge again on the moved target.
#[test]
fn a_saved_merge_whose_target_moved_is_made_again() {
    let fixture: Fixture = fixture("merge-saved-target-moved-made-again");
    let repo: PathBuf = diverged(&fixture, "repo");
    let first: String = save_behind_a_held_lock(&fixture, repo.as_path());
    assert!(
        first.contains("has moved by then"),
        "the first message says what a moved target brings: {first}"
    );
    release_held_lock(repo.as_path());
    let moved: String =
        commit_of_another_session(&fixture, repo.as_path(), "moved.txt", "moved\n");
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_landed_on(&fixture, repo.as_path(), moved.as_str(), text.as_str());
    assert!(text.contains("was made again"), "it is said: {text}");
    assert_eq!(
        std::fs::read_to_string(repo.join("f.txt")).expect("f.txt"),
        "f.txt feature\n"
    );
    assert_eq!(answer(&fixture, repo.as_path(), &["status", "--porcelain=v1"]), "");
    remove_settled(&fixture);
}

/// A merge that needs the word-level second pass on the moved target gets it.
#[test]
fn a_saved_merge_made_again_runs_the_second_pass() {
    let fixture: Fixture = fixture("merge-saved-target-moved-second-pass");
    let repo: PathBuf = diverged(&fixture, "repo");
    git(&fixture, repo.as_path(), &["switch", "--quiet", "feature"]);
    commit_of_another_session(&fixture, repo.as_path(), "u.txt", "U.TXT base\n");
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    let moved: String =
        commit_of_another_session(&fixture, repo.as_path(), "u.txt", "u.txt BASE\n");
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_landed_on(&fixture, repo.as_path(), moved.as_str(), text.as_str());
    assert_eq!(
        std::fs::read_to_string(repo.join("u.txt")).expect("u.txt"),
        "U.TXT BASE\n",
        "{text}"
    );
    remove_settled(&fixture);
}

/// A conflict with the moved target leaves the merge unmade,
/// and both the command that tried and the next command in the merged branch's worktree name it.
#[test]
fn a_saved_merge_that_conflicts_with_the_moved_target_is_named_in_both_worktrees() {
    let fixture: Fixture = fixture("merge-saved-target-moved-conflict");
    let repo: PathBuf = diverged(&fixture, "repo");
    let other: PathBuf = fixture.root.join("feature-worktree");
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            other.to_str().expect("a UTF-8 fixture path"),
            "feature",
        ],
    );
    save_behind_a_held_lock(&fixture, repo.as_path());
    let saved: String = kept_refs(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    let moved: String =
        commit_of_another_session(&fixture, repo.as_path(), "f.txt", "f.txt of main\n");
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    for part in ["merge of feature into main", "was not made again", "conflicts", "f.txt"] {
        assert!(text.contains(part), "{part} is said by the command that tried: {text}");
    }
    assert_eq!(answer(&fixture, repo.as_path(), &["rev-parse", "main"]), moved);
    assert_eq!(kept_refs(&fixture, repo.as_path()), saved, "the commit stays kept");
    assert_eq!(answer(&fixture, repo.as_path(), &["status", "--porcelain=v1"]), "");
    let there: String = said(&fixture, other.as_path(), &["status", "--porcelain=v1"]);
    for part in ["merge of feature into main", "was not made again", "conflicts", "f.txt"] {
        assert!(there.contains(part), "{part} is said in feature's worktree: {there}");
    }
    let again: String = said(&fixture, other.as_path(), &["status", "--porcelain=v1"]);
    assert!(!again.contains("was not made again"), "it is said once: {again}");
    remove_settled(&fixture);
}

/// A target that already holds the merged branch gets no second merge.
#[test]
fn a_saved_merge_the_person_made_by_hand_is_not_made_again() {
    let fixture: Fixture = fixture("merge-saved-target-moved-by-hand");
    let repo: PathBuf = diverged(&fixture, "repo");
    save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    git(&fixture, repo.as_path(), &["merge", "--quiet", "--no-ff", "--no-edit", "feature"]);
    let by_hand: String = answer(&fixture, repo.as_path(), &["rev-parse", "main"]);
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(
        answer(&fixture, repo.as_path(), &["rev-parse", "main"]),
        by_hand,
        "{text}"
    );
    assert_eq!(records_of(repo.as_path()), Vec::<PathBuf>::new(), "{text}");
    assert!(!text.contains("was not made again"), "nothing is missing: {text}");
    remove_settled(&fixture);
}

/// A target taken back past the commit the merge was saved on is not merged into.
#[test]
fn a_saved_merge_whose_target_was_taken_back_is_not_made_again() {
    let fixture: Fixture = fixture("merge-saved-target-moved-back");
    let repo: PathBuf = diverged(&fixture, "repo");
    save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    git(&fixture, repo.as_path(), &["reset", "--quiet", "--hard", "HEAD^"]);
    let back: String = answer(&fixture, repo.as_path(), &["rev-parse", "main"]);
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(
        answer(&fixture, repo.as_path(), &["rev-parse", "main"]),
        back,
        "{text}"
    );
    assert!(text.contains("was not made again"), "{text}");
    remove_settled(&fixture);
}

/// The person's uncommitted edit on a path the merge changes is never written over.
#[test]
fn a_saved_merge_over_an_edit_on_the_moved_target_is_not_made_again() {
    let fixture: Fixture = fixture("merge-saved-target-moved-edited");
    let repo: PathBuf = diverged(&fixture, "repo");
    save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    let moved: String =
        commit_of_another_session(&fixture, repo.as_path(), "moved.txt", "moved\n");
    std::fs::write(repo.join("g.txt"), b"mine\n").expect("the person's edit");
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(answer(&fixture, repo.as_path(), &["rev-parse", "main"]), moved);
    assert_eq!(
        std::fs::read_to_string(repo.join("g.txt")).expect("g.txt"),
        "mine\n",
        "{text}"
    );
    assert!(text.contains("was not made again"), "{text}");
    remove_settled(&fixture);
}

/// While the lock is still held,
/// a moved target waits and nothing is dropped.
#[test]
fn a_saved_merge_whose_target_moved_waits_while_the_lock_is_held() {
    let fixture: Fixture = fixture("merge-saved-target-moved-still-locked");
    let repo: PathBuf = diverged(&fixture, "repo");
    save_behind_a_held_lock(&fixture, repo.as_path());
    let between: String = answer(
        &fixture,
        repo.as_path(),
        &["commit-tree", "-p", "HEAD", "-m", "between", "HEAD^{tree}"],
    );
    git(&fixture, repo.as_path(), &["update-ref", "HEAD", between.as_str()]);
    let waiting: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(records_of(repo.as_path()).len(), 1, "the merge waits: {waiting}");
    release_held_lock(repo.as_path());
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_landed_on(&fixture, repo.as_path(), between.as_str(), text.as_str());
    remove_settled(&fixture);
}
