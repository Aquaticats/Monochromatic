//! What:
//!  Controls of the sentence a person reads about an object a removal would leave named by nothing.
//! Why:
//!  A person decides about their own work,
//!  so the sentence has to name the object and the command that keeps it,
//!  and the state a stopped `git notes merge` is kept in has a command of its own.
//!  The reading that finds these objects has its controls in
//!  `worktree_removal_keeps_git_work_tests.rs`,
//!  and the records of a stopped merge theirs in
//!  `worktree_removal_a_notes_merge_that_stopped_tests.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(sentence('/repo/topic', held)).toContain('branch');
//! ```

use super::{
    Held,
    sentence,
};
use std::path::Path;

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
///  A commit a stopped `git notes merge` holds is kept by finishing or ending that merge,
///  and the sentence names the record,
///  the commit,
///  the worktree it runs in,
///  and both commands.
/// Why:
///  A branch does not end that state:
///  the person has to run one of the merge's own commands before the worktree may go,
///  and a sentence that offered `git branch` instead would name a command that leaves the merge stopped.
#[test]
fn the_sentence_for_a_stopped_notes_merge_names_the_record_and_the_two_commands() {
    let object: String = String::from("0f1af2e0f2956d2a1b0c9d8e7f6a5b4c3d2e1f00");
    let held: Held = Held {
        object: object.clone(),
        kind: String::from("commit"),
        holder: String::from(
            "the record `NOTES_MERGE_PARTIAL` of a `git notes merge` that stopped",
        ),
    };
    let said: String = sentence(Path::new("/repo/topic"), &held);
    assert!(said.contains("NOTES_MERGE_PARTIAL"), "{said}");
    assert!(said.contains(&object[..12]), "{said}");
    assert!(said.contains("git notes merge --commit"), "{said}");
    assert!(said.contains("git notes merge --abort"), "{said}");
    assert!(said.contains("/repo/topic"), "{said}");
    assert!(!said.contains("git branch"), "{said}");
}
