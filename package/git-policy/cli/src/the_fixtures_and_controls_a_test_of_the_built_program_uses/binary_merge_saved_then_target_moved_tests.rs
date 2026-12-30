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
    wrapped_commit,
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
///  The type of that fixture,
///  and a commit service of its own.
/// Why:
///  The helpers here take the fixture,
///  and a push and a sweep need the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Fixture, FixtureService } from './support_fixture_service';
/// ```
use crate::support_fixture_service::{
    Fixture,
    FixtureService,
};
/// What:
///  Start the commit service of a fixture.
/// Why:
///  The push and the sweep are its work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startFixtureService } from './support_fixture_service_start';
/// ```
use crate::support_fixture_service_start::start_fixture_service;
/// What:
///  What a command answered:
///  its status and its two streams.
/// Why:
///  The tests read what was said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { observe, type Observed } from './support_observation';
/// ```
use crate::support_observation::{
    Observed,
    observe,
};
/// What:
///  Wait until the service has no queued work left.
/// Why:
///  A push and a sweep end after the command that queued them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { settleServiceWork } from './support_observation_waiting_for_the_after_commit_work';
/// ```
use crate::support_observation_waiting_for_the_after_commit_work::settle_service_work;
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
    super::support_git_processes_of_a_repository::hold_index_lock(repo);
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
    super::support_git_processes_of_a_repository::release_index_lock(repo);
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
    git(
        fixture,
        repo,
        &["commit", "--quiet", "--message=other", "--", name],
    );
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
///  The wait markers left beside the merge records.
/// Why:
///  A record that is gone must leave no marker behind either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waitingMarkers = (repo) => readdirSync('.git/monochromatic-git-policy-cli-merges').filter((n) => n.endsWith('.waiting'));
/// ```
fn waiting_markers_of(repo: &Path) -> Vec<PathBuf> {
    let folder: PathBuf = repo.join(".git/monochromatic-git-policy-cli-merges");
    let Ok(entries) = std::fs::read_dir(folder.as_path()) else {
        return Vec::new();
    };
    return entries
        .flatten()
        .map(|entry| return entry.path())
        .filter(|path| return path.extension().is_some_and(|ext| return ext == "waiting"))
        .collect();
}

/// What:
///  The notices left for the worktrees of branches whose saved merge was not made again.
/// Why:
///  A notice is a file of its own,
///  and no notice may stay after its branch is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notices = readdirSync('.git/monochromatic-git-policy-cli/unmade-merge-notices');
/// ```
fn notices_of(repo: &Path) -> Vec<PathBuf> {
    let folder: PathBuf = repo.join(".git/monochromatic-git-policy-cli/unmade-merge-notices");
    let Ok(entries) = std::fs::read_dir(folder.as_path()) else {
        return Vec::new();
    };
    return entries.flatten().map(|entry| return entry.path()).collect();
}

/// What:
///  The command printed in one line after the given introduction.
/// Why:
///  The test runs exactly the words the person was told to type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const printedCommand = (line, intro) => line.split(intro)[1].split('`')[0];
/// ```
fn printed_command(
    line: &str,
    introduction: &str,
) -> String {
    let (_, rest) = line
        .split_once(introduction)
        .unwrap_or_else(|| panic!("the line names the command after {introduction:?}: {line}"));
    let (command, _) = rest
        .split_once('`')
        .unwrap_or_else(|| panic!("the printed command ends at a backtick: {line}"));
    return command.to_owned();
}

/// What:
///  Run one printed plain Git command of the form `git ...` in the repository.
/// Why:
///  The person copies the printed words and Git runs them outside the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runPrintedGit = (command) => git(command.split(' ').slice(1));
/// ```
fn run_printed_git(
    fixture: &Fixture,
    repo: &Path,
    command: &str,
) -> std::process::Output {
    let parts: Vec<&str> = command.split_whitespace().collect();
    assert_eq!(
        parts.first(),
        Some(&"git"),
        "the printed command starts with git: {command}"
    );
    return crate::support_native_git_command::native_git(fixture, repo, &parts[1..]);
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
    let moved: String = commit_of_another_session(&fixture, repo.as_path(), "moved.txt", "moved\n");
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_landed_on(&fixture, repo.as_path(), moved.as_str(), text.as_str());
    assert!(text.contains("was made again"), "it is said: {text}");
    assert_eq!(
        std::fs::read_to_string(repo.join("f.txt")).expect("f.txt"),
        "f.txt feature\n"
    );
    assert_eq!(
        answer(&fixture, repo.as_path(), &["status", "--porcelain=v1"]),
        ""
    );
    remove_settled(&fixture);
}

/// A merge saved behind a lock,
/// then two commits by others on the target,
/// lands on top of both and the next command says that it finished it.
#[test]
fn a_saved_merge_lands_on_top_of_two_commits_and_says_it_finished_it() {
    let fixture: Fixture = fixture("merge-saved-target-moved-two-commits");
    let repo: PathBuf = diverged(&fixture, "repo");
    let _first: String = save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    let _one: String = commit_of_another_session(&fixture, repo.as_path(), "one.txt", "one\n");
    let two: String = commit_of_another_session(&fixture, repo.as_path(), "two.txt", "two\n");
    let feature: String = answer(&fixture, repo.as_path(), &["rev-parse", "feature"]);
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(
        answer(
            &fixture,
            repo.as_path(),
            &["log", "-1", "--format=%P", "main"]
        ),
        format!("{two} {feature}"),
        "the merge lands on top of both commits: {text}"
    );
    assert!(
        text.contains("finished the merge saved on"),
        "the command says it finished the saved merge: {text}"
    );
    assert_eq!(records_of(repo.as_path()), Vec::<PathBuf>::new(), "{text}");
    assert_eq!(kept_refs(&fixture, repo.as_path()), "", "{text}");
    assert_eq!(
        answer(&fixture, repo.as_path(), &["status", "--porcelain=v1"]),
        ""
    );
    remove_settled(&fixture);
}

/// A held index lock on the next command leaves the saved merge waiting,
/// says that it waits and how to finish it,
/// and the command after the lock lands it.
#[test]
fn a_saved_merge_whose_target_moved_waits_for_a_second_lock_and_says_so() {
    let fixture: Fixture = fixture("merge-saved-target-moved-second-lock");
    let repo: PathBuf = diverged(&fixture, "repo");
    save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    let _one: String = commit_of_another_session(&fixture, repo.as_path(), "one.txt", "one\n");
    let two: String = commit_of_another_session(&fixture, repo.as_path(), "two.txt", "two\n");
    super::support_git_processes_of_a_repository::hold_index_lock(&repo);
    let waiting: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert!(
        waiting.contains("waits for the index lock")
            && waiting.contains("A command run once that lock is free"),
        "the command says the saved merge waits and how to finish it: {waiting}"
    );
    assert_eq!(
        records_of(repo.as_path()).len(),
        1,
        "the record stays: {waiting}"
    );
    assert_eq!(
        answer(&fixture, repo.as_path(), &["rev-parse", "main"]),
        two,
        "the branch did not move while the lock stood"
    );
    release_held_lock(repo.as_path());
    let landed: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let feature: String = answer(&fixture, repo.as_path(), &["rev-parse", "feature"]);
    assert_eq!(
        answer(
            &fixture,
            repo.as_path(),
            &["log", "-1", "--format=%P", "main"]
        ),
        format!("{two} {feature}"),
        "the merge lands once the lock is free: {landed}"
    );
    assert_eq!(
        records_of(repo.as_path()),
        Vec::<PathBuf>::new(),
        "{landed}"
    );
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

/// A conflict with the moved target leaves the merge unmade and the record waiting,
/// and the command says what it waits for and how to finish the saved commit.
#[test]
fn a_saved_merge_that_conflicts_with_the_moved_target_waits_and_says_so() {
    let fixture: Fixture = fixture("merge-saved-target-moved-conflict");
    let repo: PathBuf = diverged(&fixture, "repo");
    save_behind_a_held_lock(&fixture, repo.as_path());
    let saved: String = kept_refs(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    let moved: String =
        commit_of_another_session(&fixture, repo.as_path(), "f.txt", "f.txt of main\n");
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    for part in [
        "merge of feature into main",
        "still waits",
        "conflicts",
        "f.txt",
        "git merge ",
    ] {
        assert!(
            text.contains(part),
            "{part} is said by the command that tried: {text}"
        );
    }
    assert_eq!(
        answer(&fixture, repo.as_path(), &["rev-parse", "main"]),
        moved
    );
    assert_eq!(
        records_of(repo.as_path()).len(),
        1,
        "the record stays: {text}"
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        saved,
        "the commit stays kept"
    );
    assert_eq!(
        answer(&fixture, repo.as_path(), &["status", "--porcelain=v1"]),
        ""
    );
    let again: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert!(
        !again.contains("still waits"),
        "the wait line is said once: {again}"
    );
    let report: String = said(
        &fixture,
        repo.as_path(),
        &["monochromatic-git-policy-cli", "doctor", "--every-line"],
    );
    assert!(
        report.contains("still waits") && report.contains("git merge "),
        "doctor names the waiting merge: {report}"
    );
    remove_settled(&fixture);
}

/// A target that already holds the merged branch gets no second merge.
#[test]
fn a_saved_merge_the_person_made_by_hand_is_not_made_again() {
    let fixture: Fixture = fixture("merge-saved-target-moved-by-hand");
    let repo: PathBuf = diverged(&fixture, "repo");
    save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    git(
        &fixture,
        repo.as_path(),
        &["merge", "--quiet", "--no-ff", "--no-edit", "feature"],
    );
    let by_hand: String = answer(&fixture, repo.as_path(), &["rev-parse", "main"]);
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(
        answer(&fixture, repo.as_path(), &["rev-parse", "main"]),
        by_hand,
        "{text}"
    );
    assert_eq!(records_of(repo.as_path()), Vec::<PathBuf>::new(), "{text}");
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        "",
        "the saved merge counts as done and its ref goes: {text}"
    );
    assert_eq!(
        answer(
            &fixture,
            repo.as_path(),
            &["rev-list", "--merges", "--count", "main"]
        ),
        "1",
        "no second merge is made: {text}"
    );
    assert!(
        !text.contains("was not made again"),
        "nothing is missing: {text}"
    );
    remove_settled(&fixture);
}

/// A target taken back past the commit the merge was saved on is not merged into.
#[test]
fn a_saved_merge_whose_target_was_taken_back_is_not_made_again() {
    let fixture: Fixture = fixture("merge-saved-target-moved-back");
    let repo: PathBuf = diverged(&fixture, "repo");
    save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    git(
        &fixture,
        repo.as_path(),
        &["reset", "--quiet", "--hard", "HEAD^"],
    );
    let back: String =
        commit_of_another_session(&fixture, repo.as_path(), "instead.txt", "instead\n");
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(
        answer(&fixture, repo.as_path(), &["rev-parse", "main"]),
        back,
        "{text}"
    );
    assert!(text.contains("was not made again"), "{text}");
    remove_settled(&fixture);
}

/// The person's uncommitted edit on a path the merge changes is never written over,
/// the record stays,
/// the line is said once,
/// and the next command after the edit goes makes the merge again.
#[test]
fn a_saved_merge_over_an_edit_waits_and_is_made_again_after_the_edit_goes() {
    let fixture: Fixture = fixture("merge-saved-target-moved-edited");
    let repo: PathBuf = diverged(&fixture, "repo");
    save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    let moved: String = commit_of_another_session(&fixture, repo.as_path(), "moved.txt", "moved\n");
    std::fs::write(repo.join("g.txt"), b"mine\n").expect("the person's edit");
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(
        answer(&fixture, repo.as_path(), &["rev-parse", "main"]),
        moved
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("g.txt")).expect("g.txt"),
        "mine\n",
        "{text}"
    );
    assert!(
        text.contains("still waits") && text.contains("uncommitted changes"),
        "the line says what it waits for: {text}"
    );
    assert!(
        !text.contains("was not made again"),
        "the saved merge is not ended for good: {text}"
    );
    assert_eq!(
        records_of(repo.as_path()).len(),
        1,
        "the record stays: {text}"
    );
    let again: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert!(
        !again.contains("still waits"),
        "the wait line is not repeated by every command: {again}"
    );
    assert_eq!(
        records_of(repo.as_path()).len(),
        1,
        "the record still waits: {again}"
    );
    git(&fixture, repo.as_path(), &["checkout", "--", "g.txt"]);
    let landed: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_landed_on(&fixture, repo.as_path(), moved.as_str(), landed.as_str());
    remove_settled(&fixture);
}

/// A merge saved behind a lock is made again with the commit that was typed,
/// even when the typed branch has moved on since,
/// and the line names that commit and says the branch moved on.
#[test]
fn a_saved_merge_behind_a_lock_uses_the_typed_commit_after_the_branch_moved_on() {
    let fixture: Fixture = fixture("merge-saved-target-moved-typed-commit-moved");
    let repo: PathBuf = diverged(&fixture, "repo");
    let typed_at_save: String = answer(&fixture, repo.as_path(), &["rev-parse", "feature"]);
    save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    git(&fixture, repo.as_path(), &["switch", "--quiet", "feature"]);
    let typed_now: String =
        commit_of_another_session(&fixture, repo.as_path(), "later.txt", "later\n");
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let moved: String = commit_of_another_session(&fixture, repo.as_path(), "moved.txt", "moved\n");
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(
        answer(
            &fixture,
            repo.as_path(),
            &["log", "-1", "--format=%P", "main"]
        ),
        format!("{moved} {typed_at_save}"),
        "the merge lands the commit that was typed, not the branch's newer commit: {text}"
    );
    assert!(
        text.contains(typed_at_save.as_str()),
        "the line names the typed commit: {text}"
    );
    assert!(
        text.contains("has moved on since the merge was typed")
            && text.contains(typed_now.as_str()),
        "the line says the branch moved on since: {text}"
    );
    assert!(
        !repo.join("later.txt").exists(),
        "the newer commit of the branch is not in the checkout: {text}"
    );
    assert_eq!(records_of(repo.as_path()), Vec::<PathBuf>::new(), "{text}");
    assert_eq!(kept_refs(&fixture, repo.as_path()), "", "{text}");
    remove_settled(&fixture);
}

/// A merge saved behind a lock is made again with the commit that was typed
/// even when the typed branch was deleted since.
#[test]
fn a_saved_merge_behind_a_lock_uses_the_typed_commit_after_the_branch_was_deleted() {
    let fixture: Fixture = fixture("merge-saved-target-moved-typed-commit-deleted");
    let repo: PathBuf = diverged(&fixture, "repo");
    let typed_at_save: String = answer(&fixture, repo.as_path(), &["rev-parse", "feature"]);
    save_behind_a_held_lock(&fixture, repo.as_path());
    git(
        &fixture,
        repo.as_path(),
        &["branch", "--delete", "--force", "feature"],
    );
    release_held_lock(repo.as_path());
    let moved: String = commit_of_another_session(&fixture, repo.as_path(), "moved.txt", "moved\n");
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(
        answer(
            &fixture,
            repo.as_path(),
            &["log", "-1", "--format=%P", "main"]
        ),
        format!("{moved} {typed_at_save}"),
        "the merge lands the commit that was typed: {text}"
    );
    assert!(
        text.contains(typed_at_save.as_str()) && text.contains("is gone since the merge was typed"),
        "the line names the typed commit and says the branch is gone: {text}"
    );
    assert_eq!(records_of(repo.as_path()), Vec::<PathBuf>::new(), "{text}");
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
    git(
        &fixture,
        repo.as_path(),
        &["update-ref", "HEAD", between.as_str()],
    );
    let saved: String = kept_refs(&fixture, repo.as_path());
    let waiting: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(
        records_of(repo.as_path()).len(),
        1,
        "the merge waits: {waiting}"
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        saved,
        "nothing is made yet: {waiting}"
    );
    release_held_lock(repo.as_path());
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_landed_on(&fixture, repo.as_path(), between.as_str(), text.as_str());
    remove_settled(&fixture);
}

/// The merge made again is pushed once,
/// and the sweep of landed worktrees runs for it.
#[test]
fn a_saved_merge_made_again_is_pushed_once_and_swept_after() {
    let fixture: Fixture = fixture("merge-saved-target-moved-push");
    let repo: PathBuf = diverged(&fixture, "repo");
    let remote: PathBuf = fixture.root.join("remote.git");
    let remote_text: &str = remote.to_str().expect("a UTF-8 fixture path");
    git(
        &fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            remote_text,
        ],
    );
    git(
        &fixture,
        repo.as_path(),
        &["remote", "add", "origin", remote_text],
    );
    git(
        &fixture,
        repo.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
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
    let service: FixtureService = start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    let run = |arguments: &[&str]| -> String {
        let mut command = wrapped_commit(&fixture, repo.as_path(), arguments);
        command.env("XDG_RUNTIME_DIR", &service.runtime);
        let observed: Observed = observe(&mut command, b"");
        let text: String = String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
        assert_eq!(observed.code, Some(0), "{arguments:?} exits 0: {text}");
        return text;
    };
    super::support_git_processes_of_a_repository::hold_index_lock(&repo);
    run(&["merge", "--no-ff", "--no-edit", "feature"]);
    settle_service_work(repo.as_path());
    release_held_lock(repo.as_path());
    let moved: String = commit_of_another_session(&fixture, repo.as_path(), "moved.txt", "moved\n");
    let text: String = run(&["status", "--porcelain=v1"]);
    settle_service_work(repo.as_path());
    assert_landed_on(&fixture, repo.as_path(), moved.as_str(), text.as_str());
    assert_eq!(
        answer(&fixture, remote.as_path(), &["rev-parse", "main"]),
        answer(&fixture, repo.as_path(), &["rev-parse", "main"]),
        "the remote holds the merge: {text}"
    );
    let work: PathBuf = repo.join(".git/monochromatic-git-policy-cli/work");
    let pushes: usize = ["pending", "claimed", "recovering", "done", "failed"]
        .iter()
        .map(|state| {
            return std::fs::read_dir(work.join(state)).map_or(0, |listing| {
                return listing
                    .flatten()
                    .filter(|entry| return entry.file_name().to_string_lossy().starts_with("push-"))
                    .count();
            });
        })
        .sum();
    assert_eq!(pushes, 1, "one push record stands: {text}");
    let sweeps: usize = std::fs::read_dir(work.join("done")).map_or(0, |listing| {
        return listing
            .flatten()
            .filter(|entry| {
                return entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("landed-sweep-");
            })
            .count();
    });
    assert_eq!(sweeps, 1, "the sweep of landed worktrees ran: {text}");
    remove_settled(&fixture);
}

/// Edits captured with the save are kept,
/// and the branch's worktree hears that it did not land.
#[test]
fn a_saved_merge_that_captured_edits_is_named_when_its_target_moved() {
    let fixture: Fixture = fixture("merge-saved-target-moved-captured");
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
    std::fs::write(repo.join("g.txt"), b"g.txt base\nmine\n").expect("the person's edit");
    save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    let moved: String = commit_of_another_session(&fixture, repo.as_path(), "moved.txt", "moved\n");
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(
        answer(&fixture, repo.as_path(), &["rev-parse", "main"]),
        moved
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("g.txt")).expect("g.txt"),
        "g.txt base\nmine\n",
        "{text}"
    );
    let there: String = said(&fixture, other.as_path(), &["status", "--porcelain=v1"]);
    assert!(there.contains("saved over uncommitted changes"), "{there}");
    remove_settled(&fixture);
}

/// While another merge is open the saved merge waits and that merge is left as it is,
/// and it lands after the open one concludes.
#[test]
fn a_saved_merge_whose_target_moved_waits_while_another_merge_is_open() {
    let fixture: Fixture = fixture("merge-saved-target-moved-open-merge");
    let repo: PathBuf = diverged(&fixture, "repo");
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "third"],
    );
    commit_of_another_session(&fixture, repo.as_path(), "third.txt", "third\n");
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    commit_of_another_session(&fixture, repo.as_path(), "moved.txt", "moved\n");
    git(
        &fixture,
        repo.as_path(),
        &["merge", "--quiet", "--no-ff", "--no-commit", "third"],
    );
    let saved: String = kept_refs(&fixture, repo.as_path());
    let waiting: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(
        records_of(repo.as_path()).len(),
        1,
        "the merge waits: {waiting}"
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        saved,
        "nothing is made yet: {waiting}"
    );
    assert!(repo.join(".git/MERGE_HEAD").exists(), "{waiting}");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--no-edit"],
    );
    let concluded: String = answer(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_landed_on(&fixture, repo.as_path(), concluded.as_str(), text.as_str());
    remove_settled(&fixture);
}

/// A worktree switched to another branch gets nothing of the saved merge.
#[test]
fn a_saved_merge_is_not_made_again_on_another_branch() {
    let fixture: Fixture = fixture("merge-saved-target-moved-other-branch");
    let repo: PathBuf = diverged(&fixture, "repo");
    save_behind_a_held_lock(&fixture, repo.as_path());
    let saved: String = kept_refs(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "elsewhere"],
    );
    let elsewhere: String =
        commit_of_another_session(&fixture, repo.as_path(), "moved.txt", "moved\n");
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(
        answer(&fixture, repo.as_path(), &["rev-parse", "elsewhere"]),
        elsewhere,
        "{text}"
    );
    assert_eq!(
        records_of(repo.as_path()).len(),
        1,
        "the merge stays saved: {text}"
    );
    assert_eq!(kept_refs(&fixture, repo.as_path()), saved, "{text}");
    remove_settled(&fixture);
}

/// A signed saved merge is not signed again without the person,
/// and is named.
#[test]
fn a_saved_merge_that_was_signed_is_not_made_again() {
    let fixture: Fixture = fixture("merge-saved-target-moved-signed");
    let repo: PathBuf = diverged(&fixture, "repo");
    save_behind_a_held_lock(&fixture, repo.as_path());
    let side_ref: String = kept_refs(&fixture, repo.as_path());
    let raw: String = git_text(
        &fixture,
        repo.as_path(),
        &["cat-file", "commit", side_ref.as_str()],
    );
    let signed: String = raw.replacen("\n\n", "\ngpgsig stand-in\n\n", 1);
    let file: PathBuf = fixture.root.join("signed-commit");
    std::fs::write(file.as_path(), signed.as_bytes()).expect("the signed commit");
    let oid: String = answer(
        &fixture,
        repo.as_path(),
        &[
            "hash-object",
            "-t",
            "commit",
            "-w",
            "--",
            file.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    git(
        &fixture,
        repo.as_path(),
        &["update-ref", side_ref.as_str(), oid.as_str()],
    );
    let record: PathBuf = records_of(repo.as_path())[0].clone();
    let written: String = std::fs::read_to_string(record.as_path()).expect("the record");
    let value: serde_json::Value = serde_json::from_str(written.as_str()).expect("record JSON");
    let before: &str = value["newOid"].as_str().expect("the saved commit");
    std::fs::write(record.as_path(), written.replace(before, oid.as_str())).expect("the record");
    release_held_lock(repo.as_path());
    let moved: String = commit_of_another_session(&fixture, repo.as_path(), "moved.txt", "moved\n");
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(
        answer(&fixture, repo.as_path(), &["rev-parse", "main"]),
        moved,
        "{text}"
    );
    assert!(text.contains("is signed"), "{text}");
    remove_settled(&fixture);
}

/// What:
///  A notice of a saved merge whose branch was deleted is told once and removed
///  by the next command in the worktree that has the target branch checked out,
///  and the line says plainly that the branch no longer exists.
/// Why:
///  No worktree will check out a branch that is gone,
///  so its notice would stand unread for ever (issue 7290).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// branchDeleted(); await status(); expect(says('no longer exists')).toBe(true); expect(notices()).toEqual([]);
/// ```
#[test]
fn a_notice_of_a_gone_branch_is_told_once_and_removed_in_the_targets_worktree() {
    let fixture: Fixture = fixture("merge-notice-gone-branch");
    let repo: PathBuf = diverged(&fixture, "repo");
    save_behind_a_held_lock(&fixture, repo.as_path());
    let side_ref: String = kept_refs(&fixture, repo.as_path());
    let raw: String = git_text(
        &fixture,
        repo.as_path(),
        &["cat-file", "commit", side_ref.as_str()],
    );
    let signed: String = raw.replacen("\n\n", "\ngpgsig stand-in\n\n", 1);
    let file: PathBuf = fixture.root.join("signed-commit");
    std::fs::write(file.as_path(), signed.as_bytes()).expect("the signed commit");
    let oid: String = answer(
        &fixture,
        repo.as_path(),
        &[
            "hash-object",
            "-t",
            "commit",
            "-w",
            "--",
            file.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    git(
        &fixture,
        repo.as_path(),
        &["update-ref", side_ref.as_str(), oid.as_str()],
    );
    let record: PathBuf = records_of(repo.as_path())[0].clone();
    let written: String = std::fs::read_to_string(record.as_path()).expect("the record");
    let value: serde_json::Value = serde_json::from_str(written.as_str()).expect("record JSON");
    let before: &str = value["newOid"].as_str().expect("the saved commit");
    std::fs::write(record.as_path(), written.replace(before, oid.as_str())).expect("the record");
    release_held_lock(repo.as_path());
    let _moved: String =
        commit_of_another_session(&fixture, repo.as_path(), "moved.txt", "moved\n");
    let first: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert!(first.contains("is signed"), "{first}");
    assert_eq!(
        notices_of(repo.as_path()).len(),
        1,
        "the notice is left: {first}"
    );
    let still_there: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert!(
        !still_there.contains("no longer exists") && notices_of(repo.as_path()).len() == 1,
        "the notice waits while its branch exists: {still_there}"
    );
    git(
        &fixture,
        repo.as_path(),
        &["branch", "--delete", "--force", "feature"],
    );
    let told: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert!(
        told.contains("the branch feature no longer exists"),
        "the line says the branch is gone: {told}"
    );
    assert!(
        notices_of(repo.as_path()).is_empty(),
        "the notice is removed once told: {told}"
    );
    let again: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert!(
        !again.contains("no longer exists") && !again.contains("was not made again"),
        "the notice is told once: {again}"
    );
    remove_settled(&fixture);
}

/// What:
///  A waiting saved merge is named by a real `commit`,
///  `merge`,
///  `pull` and `push` beside it,
///  and by another command only once for its cause.
/// Why:
///  The checkout is shared,
///  and each command that moves or publishes the branch must tell its person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await status(); expect(says('still waits')).toBe(true); await status(); expect(says('still waits')).toBe(false);
/// for (const args of [['commit','--allow-empty','-m','next'], ['merge','--abort'], ['pull'], ['push','--dry-run']]) expect((await run(args)).stderr).toContain('still waits');
/// ```
#[test]
fn a_waiting_saved_merge_is_said_by_commit_merge_pull_and_push() {
    let fixture: Fixture = fixture("merge-saved-target-moved-moving-verbs");
    let repo: PathBuf = diverged(&fixture, "repo");
    save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    let _moved: String =
        commit_of_another_session(&fixture, repo.as_path(), "f.txt", "f.txt of main\n");
    let first: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert!(
        first.contains("still waits"),
        "the first status says it: {first}"
    );
    let second: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert!(
        !second.contains("still waits"),
        "a second status does not repeat it: {second}"
    );
    for arguments in [
        vec!["commit", "--allow-empty", "--message=next"],
        vec!["merge", "--abort"],
        vec!["pull", "--no-rebase"],
        vec!["push", "--dry-run"],
    ] {
        let observed: Observed = run_commit(&fixture, repo.as_path(), arguments.as_slice());
        let text: String = String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
        assert!(
            text.contains("still waits"),
            "the command {arguments:?} names the waiting merge: {text}"
        );
    }
    remove_settled(&fixture);
}

/// What:
///  The printed give-up command drops the record,
///  its wait marker and its side ref,
///  and the next commit says nothing about the merge.
/// Why:
///  Whoever no longer wants a waiting saved merge must be able to end it with one printed command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = await status(); const cmd = printedCommand(line, 'To give the saved merge up instead, run `');
/// git(cmd); const said = await commit(); expect(said).not.toContain('still waits'); expect(records()).toEqual([]); expect(keptRefs()).toEqual([]);
/// ```
#[test]
fn a_waiting_saved_merge_is_given_up_with_the_printed_command() {
    let fixture: Fixture = fixture("merge-saved-target-moved-give-up");
    let repo: PathBuf = diverged(&fixture, "repo");
    save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    let _moved: String =
        commit_of_another_session(&fixture, repo.as_path(), "f.txt", "f.txt of main\n");
    let waiting: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let command: String = printed_command(
        waiting.as_str(),
        "To give the saved merge up instead, run `",
    );
    let _ = run_printed_git(&fixture, repo.as_path(), command.as_str());
    std::fs::write(repo.join("after.txt"), b"after\n").expect("the next file");
    git(&fixture, repo.as_path(), &["add", "--", "after.txt"]);
    let after: String = said(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=after", "--", "after.txt"],
    );
    assert!(
        !after.contains("still waits") && !after.contains("saved merge"),
        "the next commit says nothing of the given-up merge: {after}"
    );
    assert_eq!(records_of(repo.as_path()), Vec::<PathBuf>::new(), "{after}");
    assert_eq!(waiting_markers_of(repo.as_path()), Vec::<PathBuf>::new());
    assert_eq!(kept_refs(&fixture, repo.as_path()), "", "{after}");
    remove_settled(&fixture);
}

/// What:
///  After the printed hand-merge command lands the saved commit,
///  the next command says nothing and no record,
///  marker or side ref is left.
/// Why:
///  Landing it by hand is the other half of the waiting line's promise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = await status(); const cmd = printedCommand(line, 'To land the saved commit by hand, run `');
/// git(cmd); const said = await status(); expect(said).not.toContain('still waits'); expect(records()).toEqual([]); expect(keptRefs()).toEqual([]);
/// ```
#[test]
fn a_waiting_saved_merge_lands_by_hand_with_the_printed_command() {
    let fixture: Fixture = fixture("merge-saved-target-moved-hand-land");
    let repo: PathBuf = diverged(&fixture, "repo");
    save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    let moved: String = commit_of_another_session(&fixture, repo.as_path(), "moved.txt", "moved\n");
    std::fs::write(repo.join("g.txt"), b"mine\n").expect("the person's edit");
    let waiting: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let command: String =
        printed_command(waiting.as_str(), "To land the saved commit by hand, run `");
    git(&fixture, repo.as_path(), &["checkout", "--", "g.txt"]);
    let saved: String = answer(
        &fixture,
        repo.as_path(),
        &[
            "for-each-ref",
            "--format=%(objectname)",
            "refs/cli-git/kept",
        ],
    );
    let _ = run_printed_git(&fixture, repo.as_path(), command.as_str());
    let text: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert!(
        !text.contains("still waits") && !text.contains("saved merge"),
        "the next command says nothing of the handed merge: {text}"
    );
    assert_eq!(records_of(repo.as_path()), Vec::<PathBuf>::new(), "{text}");
    assert_eq!(waiting_markers_of(repo.as_path()), Vec::<PathBuf>::new());
    assert_eq!(kept_refs(&fixture, repo.as_path()), "", "{text}");
    assert_eq!(
        answer(
            &fixture,
            repo.as_path(),
            &["log", "-1", "--format=%P", "main"]
        ),
        format!("{moved} {saved}"),
        "the hand merge is main's merge commit: {text}"
    );
    remove_settled(&fixture);
}

/// What:
///  A hand merge that conflicts keeps the saved waiting line out of the person's way,
///  and after they resolve and commit it,
///  the next command drops the record and side ref silently.
/// Why:
///  The line must not come between the person and their resolution.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = await status(); const cmd = printedCommand(line, 'To land the saved commit by hand, run `');
/// git(cmd); // conflicts; expect(await status()).not.toContain('still waits'); resolve(); git commit; const after = await status(); expect(after).not.toContain('still waits'); expect(records()).toEqual([]);
/// ```
#[test]
fn a_hand_merge_that_conflicts_does_not_show_the_saved_waiting_line() {
    let fixture: Fixture = fixture("merge-saved-target-moved-hand-conflict");
    let repo: PathBuf = diverged(&fixture, "repo");
    save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    let _moved: String =
        commit_of_another_session(&fixture, repo.as_path(), "f.txt", "f.txt of main\n");
    let waiting: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let command: String =
        printed_command(waiting.as_str(), "To land the saved commit by hand, run `");
    let _ = run_printed_git(&fixture, repo.as_path(), command.as_str());
    assert!(
        repo.join(".git/MERGE_HEAD").exists(),
        "the hand merge stopped on its conflict"
    );
    let during: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert!(
        !during.contains("still waits"),
        "the saved line does not come between the person and the conflict: {during}"
    );
    std::fs::write(repo.join("f.txt"), b"resolved\n").expect("the resolution");
    git(&fixture, repo.as_path(), &["add", "--", "f.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--no-edit"],
    );
    let after: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert!(
        !after.contains("still waits") && !after.contains("saved merge"),
        "the line after the resolution says nothing: {after}"
    );
    assert_eq!(records_of(repo.as_path()), Vec::<PathBuf>::new(), "{after}");
    assert_eq!(waiting_markers_of(repo.as_path()), Vec::<PathBuf>::new());
    assert_eq!(kept_refs(&fixture, repo.as_path()), "", "{after}");
    remove_settled(&fixture);
}

/// What:
///  A help request of merge,
///  commit,
///  pull or push does not wait for a saved merge
///  and says no waiting line.
/// Why:
///  A help page moves nothing and must answer at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const args of [['merge','--help'], ['merge','-h'], ['help','merge'], ['commit','--help'], ['pull','--help'], ['push','--help']]) { const r = await run(args); expect(r.stderr).not.toContain('still waits'); expect(r.code).toBe(0); }
/// ```
#[test]
fn help_requests_do_not_wait_for_a_saved_merge() {
    let fixture: Fixture = fixture("merge-saved-target-moved-help");
    let repo: PathBuf = diverged(&fixture, "repo");
    save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    let _moved: String =
        commit_of_another_session(&fixture, repo.as_path(), "f.txt", "f.txt of main\n");
    let first: String = said(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert!(
        first.contains("still waits"),
        "the saved merge waits: {first}"
    );
    for arguments in [
        vec!["merge", "--help"],
        vec!["merge", "-h"],
        vec!["help", "merge"],
        vec!["commit", "--help"],
        vec!["commit", "-h"],
        vec!["pull", "--help"],
        vec!["push", "--help"],
    ] {
        let observed: Observed = run_commit(&fixture, repo.as_path(), arguments.as_slice());
        let text: String = String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
        assert!(
            !text.contains("still waits"),
            "the help request {arguments:?} says no waiting line: {text}"
        );
        assert_eq!(
            observed.code,
            Some(0),
            "the help request {arguments:?} exits 0: {text}"
        );
    }
    assert_eq!(
        records_of(repo.as_path()).len(),
        1,
        "the record still waits"
    );
    assert_eq!(
        waiting_markers_of(repo.as_path()).len(),
        1,
        "the marker still waits"
    );
    remove_settled(&fixture);
}
