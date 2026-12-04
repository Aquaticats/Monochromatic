//! Controls for the decisions of the isolated merge that need no repository.
//! The merge itself is checked against real Git through the built executable,
//! in `binary_merge_isolation_tests.rs`.

use super::*;
use crate::merge_isolation_git_reads::parse_maybe_bool;
use std::ffi::OsString;

/// The words of a merge command line as the wrapper holds them.
fn region_of(words: &[&str]) -> Vec<OsString> {
    return words.iter().map(OsString::from).collect();
}

/// What:
///  A line that names a commit to merge is a merge of a branch,
///  whatever options stand beside it;
///  a command on the merge that is open names none,
///  and does not wait for the merge it ends.
/// Why:
///   A wait in front of a command that ends the open merge would make a person wait for it,
///  so the wait a merge typed with an option the wrapper passes to Git makes falls on those three:
///  `git merge --abort`,
///  `--continue`,
///  or `--quit`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(region(['--ff-only', 'feature']).some((w) => !w.startsWith('-'))).toBe(true);
/// expect(region(['--abort']).some((w) => !w.startsWith('-'))).toBe(false);
/// ```
#[test]
fn only_a_merge_that_names_a_commit_waits_for_the_one_that_is_open() {
    for words in [
        vec!["feature"],
        vec!["--ff-only", "feature"],
        vec!["--squash", "feature"],
        vec!["-s", "ours", "feature"],
        vec!["--no-e", "feature"],
        vec!["--no-commit", "--no-ff", "feature"],
        vec!["feature", "second"],
        vec!["--no-edit", "--", "feature"],
    ] {
        assert!(names_a_commit_to_merge(&region_of(&words)), "{words:?}");
    }
    for words in [
        vec!["--abort"],
        vec!["--continue"],
        vec!["--quit"],
        vec!["--quiet", "--abort"],
        Vec::new(),
    ] {
        assert!(!names_a_commit_to_merge(&region_of(&words)), "{words:?}");
    }
}

/// What:
///  The line the wait writes names the command as it was typed.
/// Why:
///   A command line no shape of `merge_options.rs` reads has no reference to name,
///  so a line that named one would name a commit the person did not type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theCommandAsTyped(['--ff-only', 'feature'])).toBe('--ff-only feature');
/// ```
#[test]
fn the_command_is_named_as_it_was_typed() {
    assert_eq!(
        the_command_as_typed(&region_of(&["--ff-only", "feature"])),
        "--ff-only feature"
    );
    assert_eq!(the_command_as_typed(&region_of(&[])), "");
}

/// Git's boolean spellings,
/// in any letter case;
/// anything else is no answer.
#[test]
fn boolean_settings_read_as_git_reads_them() {
    for text in ["true", "TRUE", "Yes", "on", "1"] {
        assert_eq!(parse_maybe_bool(text), Some(true), "{text}");
    }
    for text in ["false", "No", "OFF", "0", ""] {
        assert_eq!(parse_maybe_bool(text), Some(false), "{text}");
    }
    for text in ["maybe", "2", "only", "ture"] {
        assert_eq!(parse_maybe_bool(text), None, "{text}");
    }
}

/// `GIT_MERGE_AUTOEDIT` wins over the terminal test;
/// with it unset,
/// a shared terminal opens the editor.
#[test]
fn the_editor_follows_the_environment_then_the_terminal() {
    assert_eq!(editor_would_open(Some("no"), true), Some(false));
    assert_eq!(editor_would_open(Some("yes"), false), Some(true));
    assert_eq!(editor_would_open(None, true), Some(true));
    assert_eq!(editor_would_open(None, false), Some(false));
    assert_eq!(editor_would_open(Some("sometimes"), false), None);
}

/// The markers of other operations in progress are the ones Git itself reports.
#[test]
fn the_operations_in_progress_are_the_ones_git_checks() {
    for name in [
        "MERGE_HEAD",
        "CHERRY_PICK_HEAD",
        "REVERT_HEAD",
        "rebase-merge",
        "rebase-apply",
        "sequencer",
    ] {
        assert!(IN_PROGRESS_MARKERS.contains(&name), "{name}");
    }
}
