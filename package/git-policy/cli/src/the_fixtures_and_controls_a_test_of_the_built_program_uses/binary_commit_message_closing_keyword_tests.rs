//! What:
//!  Binary-level controls for refusing a closing word before an issue reference in every message route:
//!  command line,
//!  file,
//!  editor,
//!  the commit service,
//!  and a merge commit the wrapper itself writes.
//! Why:
//!  Issue 7124 closed an issue through a quotation in a landed commit message,
//!  so the refusal must hold in the built program and before the branch moves.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const seen = run_commit(fixture, repo, ['commit', '-m', 'Fixes #1', '--', 'a.txt']);
//! expect(seen.code).toBe(1);
//! expect(stderrOf(seen)).toContain('Refs #N');
//! ```

use super::commit::{
    git_text,
    remove_settled,
    run_commit,
    wrapped_commit,
};
use super::merge_isolation::diverged;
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
use std::path::{
    Path,
    PathBuf,
};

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

/// Assert that the command refused the closing keyword and left the branch where it was.
fn refused_with_the_sentence(
    fixture: &Fixture,
    repo: &Path,
    observed: &Observed,
    head: &str,
    keyword: &str,
    reference: &str,
) {
    // The refusal is a blocked commit, with status 1.
    let said: String = stderr_of(observed);
    assert_eq!(observed.code, Some(1), "{said}");
    // The sentence names the word.
    assert!(said.contains(keyword), "{said}");
    // The sentence names the reference.
    assert!(said.contains(reference), "{said}");
    // The sentence names the valid form.
    assert!(said.contains("Refs #N"), "{said}");
    // The branch did not move.
    assert_eq!(
        git_text(fixture, repo, &["rev-parse", "HEAD"]),
        head,
        "the refused commit did not land"
    );
}

/// A closing word on the command line is refused before the commit lands.
#[test]
fn a_command_line_closing_word_is_refused_before_the_commit() {
    let fixture: Fixture = fixture("commit-closing-command-line");
    let repo: PathBuf = repository_with_a_staged_change(&fixture, "repo");
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let observed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=Fixes #123", "--", "a.txt"],
    );
    refused_with_the_sentence(
        &fixture,
        repo.as_path(),
        &observed,
        head.as_str(),
        "Fixes",
        "#123",
    );
    // The commit route reports the rule's own core finding.
    assert!(stderr_of(&observed).contains("\"code\":\"commit-message/closing-keyword\""));
    // The staged file remains staged, not committed.
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["status", "--porcelain=v1", "--untracked-files=all"]
        ),
        "A  a.txt\n"
    );
    remove_settled(&fixture);
}

/// A closing word read from a file is refused before the commit lands.
#[test]
fn a_file_message_with_a_closing_word_is_refused_before_the_commit() {
    let fixture: Fixture = fixture("commit-closing-file");
    let repo: PathBuf = repository_with_a_staged_change(&fixture, "repo");
    std::fs::write(repo.join("message.txt"), b"Closes #9\n").expect("message file");
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let observed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--file=message.txt", "--", "a.txt"],
    );
    refused_with_the_sentence(
        &fixture,
        repo.as_path(),
        &observed,
        head.as_str(),
        "Closes",
        "#9",
    );
    // The file route reports the rule's own core finding.
    assert!(stderr_of(&observed).contains("\"code\":\"commit-message/closing-keyword\""));
    remove_settled(&fixture);
}

/// A closing word typed in the editor is refused before the commit lands.
#[test]
fn an_editor_message_with_a_closing_word_is_refused_before_the_commit() {
    let fixture: Fixture = fixture("commit-closing-editor");
    let repo: PathBuf = repository_with_a_staged_change(&fixture, "repo");
    let editor: PathBuf = fixture.root.join("bad-editor");
    executable(
        editor.as_path(),
        b"#!/bin/sh\nprintf 'Resolve #7\\n' > \"$1\"\n",
    );
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let mut command = wrapped_commit(&fixture, repo.as_path(), &["commit", "--", "a.txt"]);
    command.env("GIT_EDITOR", editor.as_path());
    let observed: Observed = observe(&mut command, b"");
    refused_with_the_sentence(
        &fixture,
        repo.as_path(),
        &observed,
        head.as_str(),
        "Resolve",
        "#7",
    );
    // The editor route reports the rule's own core finding.
    assert!(stderr_of(&observed).contains("\"code\":\"commit-message/closing-keyword\""));
    remove_settled(&fixture);
}

/// A merge commit the wrapper writes refuses a closing word from `-m`.
#[test]
fn a_wrapper_made_merge_message_with_a_closing_word_is_refused() {
    let fixture: Fixture = fixture("merge-closing-message");
    let repo: PathBuf = diverged(&fixture, "repo");
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let observed: Observed = observe(
        &mut wrapped_commit(
            &fixture,
            repo.as_path(),
            &["merge", "--message=Fixes #8", "feature"],
        ),
        b"",
    );
    refused_with_the_sentence(
        &fixture,
        repo.as_path(),
        &observed,
        head.as_str(),
        "Fixes",
        "#8",
    );
    // A refused merge leaves the checkout clean.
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

/// A merge commit the wrapper writes refuses a closing word left by the editor too.
#[test]
fn a_wrapper_made_merge_editor_message_with_a_closing_word_is_refused() {
    let fixture: Fixture = fixture("merge-closing-editor");
    let repo: PathBuf = diverged(&fixture, "repo");
    let editor: PathBuf = fixture.root.join("bad-merge-editor");
    executable(
        editor.as_path(),
        b"#!/bin/sh\nprintf 'Resolve #11\\n' > \"$1\"\n",
    );
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    // `GIT_MERGE_AUTOEDIT=yes` makes the merge open the editor even with no terminal.
    let mut command = wrapped_commit(&fixture, repo.as_path(), &["merge", "feature"]);
    command.env("GIT_MERGE_AUTOEDIT", "yes");
    command.env("GIT_EDITOR", editor.as_path());
    let observed: Observed = observe(&mut command, b"");
    refused_with_the_sentence(
        &fixture,
        repo.as_path(),
        &observed,
        head.as_str(),
        "Resolve",
        "#11",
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

/// `Refs #N` and a word that merely contains a keyword before a number are committed normally.
#[test]
fn refs_and_words_that_only_contain_a_keyword_are_committed() {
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
    let message: String = git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%B"]);
    assert!(message.contains("Refs #123"), "{message}");
    // The branch moved by one commit.
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-list", "--count", "HEAD"]).trim(),
        "2"
    );
    remove_settled(&fixture);
}
