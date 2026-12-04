//! What:
//!  Controls of the question what Git work a removal would leave named by nothing:
//!  the records it reads,
//!  the check of a record nothing can be answered from,
//!  and the sentence a person reads.
//! Why:
//!  The reading of one record decides whether a worktree is kept or destroyed,
//!  so each shape it accepts or refuses is stated by a control of its own:
//!  a `HEAD` on a branch is no stranded commit,
//!  a `HEAD` naming a commit is read in the case Git prints,
//!  a `HEAD` naming neither stops the removal,
//!  and a reflog line or a lock file Git would not read names nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(detachedHead(admin)).toBe('0f1af2e0f295'); // and the refusals beside it
//! ```

use super::{
    Held,
    detached_head,
    is_a_reflog_file_name,
    reflog_line_names,
    sentence,
    the_answers_git_gave,
    the_message_of_a_reflog_line,
    the_same_object_name,
    the_worktrees_it_takes,
};
use crate::test_support::fixture;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A directory that stands for one worktree's own Git directory,
///  with the one record a control writes in it.
/// Why:
///  The reading takes a Git directory and asks it for `HEAD`,
///  so a control writes that one file and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const admin = anAdminWithHead('detached-head', `${'a'.repeat(40)}\n`);
/// ```
fn an_admin_with_head(
    name: &str,
    recorded: &str,
) -> PathBuf {
    let admin: PathBuf = fixture(name);
    std::fs::write(admin.join("HEAD").as_path(), recorded.as_bytes())
        .expect("the record a worktree's HEAD names");
    return admin;
}

/// What:
///  A `HEAD` that names a branch is no commit only the worktree names.
/// Why:
///  The branch outlives the removal and holds whatever that worktree was on,
///  so a question that kept a worktree for such a `HEAD` would keep every linked worktree of every repository.
#[test]
fn a_head_that_names_a_branch_is_no_detached_commit() {
    let admin: PathBuf =
        an_admin_with_head("keeps-git-work-branch-head", "ref: refs/heads/feature\n");
    assert_eq!(detached_head(admin.as_path()), Ok(None));
}

/// What:
///  A `HEAD` that names a commit is read as Git prints object names,
///  whichever case its record was written in.
/// Why:
///  Git reads both cases as the same object,
///  and a text comparison dropped a commit whose record was written in capitals,
///  which a collection then took.
#[test]
fn a_head_that_names_a_commit_is_read_in_the_case_git_prints_it() {
    // Forty hexadecimal digits, which is the length one object name has in a SHA-1 repository, written in capitals as a
    // record a person or a tool may hold it.
    let written: String = format!("{}0F1A", String::from("0F1AF2E0F295").repeat(3));
    let admin: PathBuf = an_admin_with_head(
        "keeps-git-work-capital-head",
        format!("{written}\n").as_str(),
    );
    assert_eq!(
        detached_head(admin.as_path()),
        Ok(Some(written.to_ascii_lowercase()))
    );
}

/// What:
///  A `HEAD` that names neither a branch nor a commit is the reason nothing is removed.
/// Why:
///  A killed writer can leave a torn record,
///  and it may name a commit this program cannot see:
///  answering "not detached" there would delete the only name it has.
#[test]
fn a_head_that_names_neither_is_the_reason_nothing_is_removed() {
    let admin: PathBuf = an_admin_with_head("keeps-git-work-torn-head", "0f1af2\n");
    let refused: Result<Option<String>, String> = detached_head(admin.as_path());
    let said: String = refused.expect_err("a record that names neither keeps the worktree");
    assert!(
        said.contains("names neither a branch nor a commit"),
        "{said}"
    );
}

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
///  The sentence names the commit,
///  what holds it,
///  and the one command that gives it a name outliving the worktree.
/// Why:
///  A person decides about their own commit,
///  so the reason has to say which commit it is and what to run.
#[test]
fn the_sentence_names_the_commit_and_the_command_that_keeps_it() {
    let object: String = String::from("0f1af2e0f2956d2a1b0c9d8e7f6a5b4c3d2e1f00");
    let held: Held = Held {
        object: object.clone(),
        kind: String::from("commit"),
        holder: String::from("its detached HEAD"),
    };
    let said: String = sentence(Path::new("/repo/topic"), &held);
    assert!(said.contains("its detached HEAD"), "{said}");
    assert!(said.contains(&object[..12]), "{said}");
    assert!(said.contains("branch"), "{said}");
    assert!(said.contains("/repo/topic"), "{said}");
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
