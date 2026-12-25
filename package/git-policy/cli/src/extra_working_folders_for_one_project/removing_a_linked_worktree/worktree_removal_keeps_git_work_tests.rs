//! What:
//!  Controls of the question what Git work a removal would leave named by nothing:
//!  the records it reads,
//!  and the check of a record nothing can be answered from.
//! Why:
//!  The reading of one record decides whether a worktree is kept or destroyed,
//!  so each shape it accepts or refuses is stated by a control of its own:
//!  a reflog line or a lock file Git would not read names nothing.
//!  A worktree's own `HEAD` record has its controls beside its reading
//!  (`worktree_removal_detached_head_tests.rs`),
//!  and the sentence a person reads beside the words it is written from
//!  (`worktree_removal_the_sentence_a_person_reads_tests.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(reflogLineNames(line)).toBeUndefined();
//! ```

use super::{
    is_a_reflog_file_name,
    reflog_line_names,
    the_answers_git_gave,
    the_message_of_a_reflog_line,
    the_same_object_name,
    the_worktrees_it_takes,
};
use std::path::Path;

/// What:
///  A lock file a killed Git left below `logs` is no reflog.
/// Why:
///  Git's own reader skips every file whose name is no ref name,
///  and reading a lock's lines as names once authorized a removal that took the only name of a commit.
#[test]
fn a_lock_file_a_killed_git_left_is_no_reflog() {
    assert!(is_a_reflog_file_name(b"HEAD"));
    assert!(is_a_reflog_file_name(b"refs/heads/feature"));
    assert!(!is_a_reflog_file_name(b"HEAD.lock"));
    assert!(!is_a_reflog_file_name(b"HEAD "));
}

/// What:
///  A line Git did not write as a reflog entry names nothing,
///  and one it did write names the commit it left and the commit it moved to.
/// Why:
///  The two names of a reflog line are what a removal asks about,
///  so a line of another shape is skipped rather than read as a name.
#[test]
fn a_reflog_line_git_did_not_write_names_nothing() {
    let old: String = String::from("1".repeat(40));
    let new: String = String::from("2".repeat(40));
    let written: String =
        format!("{old} {new} Fixture <fixture@example.invalid> 1700000000 +0000\tcommit\n");
    assert_eq!(
        reflog_line_names(written.as_bytes()),
        Some((old.clone(), new.clone()))
    );
    assert_eq!(reflog_line_names(b"not a reflog line\n"), None);
    assert_eq!(
        reflog_line_names(format!("{old} {new} Fixture _ 1700000000 +0000\tcommit\n").as_bytes()),
        None
    );
}

/// What:
///  A removal takes the worktree it names first.
/// Why:
///  Every question of the guard reads this list,
///  so the worktree the person typed is the one a report about it names first.
#[test]
fn the_worktrees_a_removal_takes_begin_with_the_one_it_names() {
    let taken: Vec<super::Taken> = the_worktrees_it_takes(
        Path::new("/repo/.git"),
        Path::new("/repo/topic"),
        Path::new("/repo/.git/worktrees/topic"),
    )
    .expect("a common directory that holds no registration");
    assert_eq!(taken.len(), 1);
    assert_eq!(taken[0].root, Path::new("/repo/topic"));
    assert_eq!(taken[0].admin, Path::new("/repo/.git/worktrees/topic"));
}

/// What:
///  Two object names are the same object whatever case each was written in.
/// Why:
///  This is the comparison Git makes of two names,
///  and every other answer here rests on it.
#[test]
fn two_object_names_are_compared_as_git_compares_them() {
    assert!(the_same_object_name("0f1af2e0f295", "0F1AF2E0F295",));
    assert!(!the_same_object_name("0f1af2e0f295", "0f1af2e0f296",));
}

/// What:
///  The message of a reflog line is every byte after its first tab,
///  and a line of the older shape holds none.
/// Why:
///  Git prints the message of the entry it judged beside its answer,
///  so the message is what proves which entry an answer belongs to,
///  and a log Git wrote may hold a line of either shape.
#[test]
fn a_reflog_lines_message_is_what_follows_its_first_tab() {
    assert_eq!(
        the_message_of_a_reflog_line(
            b"1 2 Fixture <fixture@example.invalid> 1700000000 +0000\tcommit: c1\n"
        ),
        "commit: c1"
    );
    assert_eq!(
        the_message_of_a_reflog_line(
            b"1 2 Fixture <fixture@example.invalid> 1700000000 +0000 commit: c1\n"
        ),
        ""
    );
}

/// What:
///  Each word Git 2.56.1 writes in a dry run's answer is read as the decision it is,
///  and an answer about other entries than the ones read is no answer.
/// Why:
///  The reading is the whole of what ties an answer to an entry:
///  a shape it did not expect must keep the worktree rather than count an entry as a name,
///  and an answer about a different number of entries or about other messages belongs to lines this program
///  did not read.
///  Both spacings after a word are measured:
///  `keep commit: c1` from a dry run over a reference named on the command line,
///  and `would prune  commit (amend): c2` with two spaces from the same run.
#[test]
fn the_answers_a_dry_run_gives_are_read_against_the_entries_it_was_asked_about() {
    let messages: Vec<&str> = vec!["commit: c1", "commit (amend): c2"];
    assert_eq!(
        the_answers_git_gave(
            "keep commit: c1\nwould prune  commit (amend): c2\n",
            &messages
        ),
        Ok(Some(vec![true, false]))
    );
    assert_eq!(
        the_answers_git_gave(
            "keep commit: c1\nwould prune commit (amend): c2\n",
            &messages
        ),
        Ok(Some(vec![true, false]))
    );
    assert_eq!(
        the_answers_git_gave("prune  commit: c1\nprune  commit (amend): c2\n", &messages),
        Ok(Some(vec![false, false]))
    );
    assert_eq!(
        the_answers_git_gave("keep commit: c1\n", &messages),
        Ok(None)
    );
    assert_eq!(
        the_answers_git_gave("keep commit: c1\nkeep commit: c3\n", &messages),
        Ok(None)
    );
    let refused: Result<Option<Vec<bool>>, String> =
        the_answers_git_gave("dropped commit: c1\n", &messages);
    assert!(
        refused
            .expect_err("a word Git does not write keeps the worktree")
            .contains("neither keeping nor pruning"),
    );
}

/// What:
///  More references than one question may name are asked about in portions,
///  and no one question's arguments hold all of them.
/// Why:
///  Issue 7320 measured one command line of 7,318 refs at 676,529 characters;
///  Git's `--all` cannot replace the names because it also reads other worktrees' logs and orphan logs,
///  so the same references are asked in bounded portions and their answers keep the entries' order.
#[test]
fn more_references_than_one_question_names_are_asked_about_in_portions() {
    use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_entries_gits_own_expiry_keeps::{
        REFERENCES_PER_EXPIRY_CALL,
        expiry_call_arguments,
        portions_of_references,
    };
    let count: usize = REFERENCES_PER_EXPIRY_CALL.saturating_add(1);
    let references: Vec<String> = (0..count)
        .map(|index| return format!("refs/heads/topic-{index}"))
        .collect();
    let asked: Vec<&str> = references.iter().map(String::as_str).collect();
    let portions = portions_of_references(asked.as_slice());
    assert!(
        portions.len() > 1,
        "more references than one question names take more than one question"
    );
    let mut asked_again: Vec<String> = Vec::new();
    for portion in portions {
        let arguments: Vec<std::ffi::OsString> =
            expiry_call_arguments(Path::new("/repo/.git"), &asked[portion.clone()]);
        let reference_words: Vec<String> = arguments
            .iter()
            .map(|word| return word.to_string_lossy().into_owned())
            .filter(|word| return word.starts_with("refs/"))
            .collect();
        assert!(
            reference_words.len() <= REFERENCES_PER_EXPIRY_CALL,
            "one question names at most the bound: {}",
            reference_words.len()
        );
        assert!(
            reference_words.len() < asked.len(),
            "one question never names every reference"
        );
        asked_again.extend(reference_words);
    }
    assert_eq!(
        asked_again, references,
        "every reference is asked about once, in its order"
    );
}
