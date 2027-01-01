//! What:
//!  Binary-level controls for warning about a closing word before an issue reference in every message route:
//!  command line,
//!  file,
//!  editor,
//!  the commit service,
//!  and a merge commit the wrapper itself writes.
//! Why:
//!  Issue 7124 closed an issue through a quotation in a landed commit message;
//!  the owner chose that the same check warns on standard error and the commit or merge goes through,
//!  so each route must make its commit and print one warning for each closing word found.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const seen = run_commit(fixture, repo, ['commit', '-m', 'Fixes #1', '--', 'a.txt']);
//! expect(seen.code).toBe(0);
//! expect(stderrOf(seen)).toContain('Refs #N');
//! expect(stderrOf(seen).match(/The closing word/g)).toHaveLength(1);
//! ```

use super::commit::{
    git_text,
    remove_settled,
    run_commit,
    wrapped_commit,
};
use super::merge_isolation::{
    diverged,
    stage_unrelated_work,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    stderr_of,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use std::ffi::OsStr;
use std::path::PathBuf;

/// The opening of every warning sentence,
/// counted to check the warning count.
const SENTENCE_OPENING: &str = "The closing word";

/// How many warning sentences a command printed on standard error.
fn warning_count(observed: &Observed) -> usize {
    return stderr_of(observed).matches(SENTENCE_OPENING).count();
}

/// A repository with one staged new file and its initial commit.
fn repository_with_a_staged_change(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    // A new file gives the commit something to save through explicit paths.
    std::fs::write(repo.join("a.txt"), b"one\n").expect("a");
    // Stage the new file with real Git.
    git(fixture, repo.as_path(), &["add", "--", "a.txt"]);
    return repo;
}

/// Assert that a closing word warned the expected number of times and its sentence names the word,
/// the reference and `Refs #N` without saying refused.
fn warned_with_the_sentence(
    observed: &Observed,
    keyword: &str,
    reference: &str,
    expected_warnings: usize,
) {
    // The commit or merge went through with status 0.
    let said: String = stderr_of(observed);
    assert_eq!(observed.code, Some(0), "{said}");
    // One warning for each closing word found.
    assert_eq!(
        warning_count(observed),
        expected_warnings,
        "the warning count is the closing-word count: {said}"
    );
    // The sentence names the word.
    assert!(said.contains(keyword), "{said}");
    // The sentence names the reference.
    assert!(said.contains(reference), "{said}");
    // The sentence names the valid form.
    assert!(said.contains("Refs #N"), "{said}");
    // The sentence no longer says refused.
    assert!(!said.contains("refused"), "{said}");
}

/// A closing word on the command line warns and the commit lands.
#[test]
fn a_command_line_closing_word_warns_and_the_commit_lands() {
    let fixture: Fixture = fixture("commit-closing-command-line");
    let repo: PathBuf = repository_with_a_staged_change(&fixture, "repo");
    let observed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=Fixes #123", "--", "a.txt"],
    );
    warned_with_the_sentence(&observed, "Fixes", "#123", 1);
    // The commit route reports the rule's own warning event.
    assert!(
        stderr_of(&observed).contains("\"code\":\"commit-message/closing-keyword-warning\""),
        "{}",
        stderr_of(&observed)
    );
    // The commit landed with the message as given.
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        "Fixes #123"
    );
    // The branch moved by one commit and the staged file is committed.
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-list", "--count", "HEAD"]).trim(),
        "2"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["status", "--porcelain=v1", "--untracked-files=all"]
        ),
        ""
    );
    remove_settled(&fixture);
}

/// A closing word read from a file warns and the commit lands.
#[test]
fn a_file_message_with_a_closing_word_warns_and_the_commit_lands() {
    let fixture: Fixture = fixture("commit-closing-file");
    let repo: PathBuf = repository_with_a_staged_change(&fixture, "repo");
    std::fs::write(repo.join("message.txt"), b"Closes #9\n").expect("message file");
    let observed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--file=message.txt", "--", "a.txt"],
    );
    warned_with_the_sentence(&observed, "Closes", "#9", 1);
    // The file route reports the rule's own warning event.
    assert!(
        stderr_of(&observed).contains("\"code\":\"commit-message/closing-keyword-warning\""),
        "{}",
        stderr_of(&observed)
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%B"]).trim(),
        "Closes #9"
    );
    remove_settled(&fixture);
}

/// A closing word typed in the editor warns and the commit lands.
#[test]
fn an_editor_message_with_a_closing_word_warns_and_the_commit_lands() {
    let fixture: Fixture = fixture("commit-closing-editor");
    let repo: PathBuf = repository_with_a_staged_change(&fixture, "repo");
    let editor: PathBuf = fixture.root.join("bad-editor");
    executable(
        editor.as_path(),
        b"#!/bin/sh\nprintf 'Resolve #7\\n' > \"$1\"\n",
    );
    let mut command = wrapped_commit(&fixture, repo.as_path(), &["commit", "--", "a.txt"]);
    command.env("GIT_EDITOR", editor.as_path());
    let observed: Observed = observe(&mut command, b"");
    warned_with_the_sentence(&observed, "Resolve", "#7", 1);
    // The editor route reports the rule's own warning event.
    assert!(
        stderr_of(&observed).contains("\"code\":\"commit-message/closing-keyword-warning\""),
        "{}",
        stderr_of(&observed)
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        "Resolve #7"
    );
    remove_settled(&fixture);
}

/// The commit service route prints one warning for each closing word before a reference and lands the commit.
#[test]
fn the_commit_service_warns_once_per_closing_word_and_the_commit_lands() {
    let fixture: Fixture = fixture("commit-closing-service-count");
    let repo: PathBuf = repository_with_a_staged_change(&fixture, "repo");
    let observed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--message=Fixes #1, closes #2, and the fix for issue #3 stays prose",
            "--",
            "a.txt",
        ],
    );
    // Two closing words stand before references; "the fix for issue #3" has no reference after the keyword.
    warned_with_the_sentence(&observed, "Fixes", "#1", 2);
    assert!(
        stderr_of(&observed).contains("closes"),
        "{}",
        stderr_of(&observed)
    );
    assert!(
        stderr_of(&observed).contains("#2"),
        "{}",
        stderr_of(&observed)
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%B"]).trim(),
        "Fixes #1, closes #2, and the fix for issue #3 stays prose"
    );
    remove_settled(&fixture);
}

/// A merge commit the wrapper writes warns once for each closing word and the merge lands.
#[test]
fn a_wrapper_made_merge_message_with_a_closing_word_warns_and_the_merge_lands() {
    let fixture: Fixture = fixture("merge-closing-message");
    let repo: PathBuf = diverged(&fixture, "repo");
    let before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let observed: Observed = observe(
        &mut wrapped_commit(
            &fixture,
            repo.as_path(),
            &["merge", "--message=Fixes #8, closes #9", "feature"],
        ),
        b"",
    );
    warned_with_the_sentence(&observed, "Fixes", "#8", 2);
    assert!(
        stderr_of(&observed).contains("closes"),
        "{}",
        stderr_of(&observed)
    );
    assert!(
        stderr_of(&observed).contains("#9"),
        "{}",
        stderr_of(&observed)
    );
    // The merge commit exists with two parents and the message as given.
    let after: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    assert_ne!(after, before, "the merge landed");
    assert!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--parents", "-n", "1", "HEAD"]
        )
        .split_whitespace()
        .count()
            == 3,
        "the merge commit has two parents"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        "Fixes #8, closes #9"
    );
    // A merge that landed leaves the checkout clean.
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["status", "--porcelain=v1", "--untracked-files=all"]
        ),
        ""
    );
    remove_settled(&fixture);
}

/// A merge commit the wrapper writes warns for a closing word left by the editor and the merge lands.
#[test]
fn a_wrapper_made_merge_editor_message_with_a_closing_word_warns_and_the_merge_lands() {
    let fixture: Fixture = fixture("merge-closing-editor");
    let repo: PathBuf = diverged(&fixture, "repo");
    let editor: PathBuf = fixture.root.join("bad-merge-editor");
    executable(
        editor.as_path(),
        b"#!/bin/sh\nprintf 'Resolve #11\\n' > \"$1\"\n",
    );
    let before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    // `GIT_MERGE_AUTOEDIT=yes` makes the merge open the editor even with no terminal.
    let mut command = wrapped_commit(&fixture, repo.as_path(), &["merge", "feature"]);
    command.env("GIT_MERGE_AUTOEDIT", "yes");
    command.env("GIT_EDITOR", editor.as_path());
    let observed: Observed = observe(&mut command, b"");
    warned_with_the_sentence(&observed, "Resolve", "#11", 1);
    let after: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    assert_ne!(after, before, "the merge landed");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        "Resolve #11"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["status", "--porcelain=v1", "--untracked-files=all"]
        ),
        ""
    );
    remove_settled(&fixture);
}

/// A merge conflict the wrapper parks prints the warning for its merge message,
/// as the command's exit status stays 1.
#[test]
fn a_parked_merge_message_with_a_closing_word_warns() {
    let fixture: Fixture = fixture("merge-closing-parked");
    let repo: PathBuf = diverged(&fixture, "repo");
    // A change on main to the same file the feature changes makes the merge conflict.
    std::fs::write(repo.join("f.txt"), b"f.txt main edit\n").expect("file");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main edits f"],
    );
    // Another session's staged work makes the wrapper park the conflict on its side ref.
    stage_unrelated_work(&fixture, repo.as_path());
    let observed: Observed = observe(
        &mut wrapped_commit(
            &fixture,
            repo.as_path(),
            &["merge", "--message=Fixes #8", "feature"],
        ),
        b"",
    );
    let said: String = stderr_of(&observed);
    // The parked merge keeps the exit status a conflict without the check has.
    assert_eq!(observed.code, Some(1), "{said}");
    assert_eq!(warning_count(&observed), 1, "{said}");
    assert!(said.contains("Fixes"), "{said}");
    assert!(said.contains("#8"), "{said}");
    assert!(said.contains("Refs #N"), "{said}");
    assert!(said.contains("parked on refs/cli-git/kept/"), "{said}");
    remove_settled(&fixture);
}

/// A merge whose message uses `Refs #N` prints no warning and the merge lands.
#[test]
fn a_wrapper_made_merge_message_with_refs_prints_no_warning_and_lands() {
    let fixture: Fixture = fixture("merge-closing-refs");
    let repo: PathBuf = diverged(&fixture, "repo");
    let before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let observed: Observed = observe(
        &mut wrapped_commit(
            &fixture,
            repo.as_path(),
            &["merge", "--message=Refs #8 and the prefix is #9", "feature"],
        ),
        b"",
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    assert_eq!(warning_count(&observed), 0, "{}", stderr_of(&observed));
    assert_ne!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        before,
        "the merge landed"
    );
    remove_settled(&fixture);
}

/// `Refs #N` and a word that merely contains a keyword before a number print no warning and commit normally.
#[test]
fn refs_and_words_that_only_contain_a_keyword_print_no_warning() {
    let fixture: Fixture = fixture("commit-closing-accepted");
    let repo: PathBuf = repository_with_a_staged_change(&fixture, "repo");
    let observed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--message=Refs #123 and the prefix is #456",
            "--",
            "a.txt",
        ],
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    assert_eq!(warning_count(&observed), 0, "{}", stderr_of(&observed));
    assert!(
        !stderr_of(&observed).contains("closing-keyword-warning"),
        "{}",
        stderr_of(&observed)
    );
    let message: String = git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%B"]);
    assert!(message.contains("Refs #123"), "{message}");
    // The branch moved by one commit.
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-list", "--count", "HEAD"]).trim(),
        "2"
    );
    remove_settled(&fixture);
}
