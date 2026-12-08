//! What:
//!  Controls for the words one landed sweep prints.
//! Why:
//!   A person whose worktree went,
//! or stayed,
//! must be able to read why and what to do,
//!  and a line that leaves out the path,
//!  the branch,
//!  or the reason is no such line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(landedSweepLines(sweep).join('\n')).toContain('because its branch refs/heads/feature is now on main');
//! ```

use super::landed_sweep_lines;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_record::WorkItem;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::{
    HandedOverWorktree,
    KeptWorktree,
    LandedSweep,
    RemovedWorktree,
    UnprovenWorktree,
};
use std::path::PathBuf;

/// A sweep that removed one worktree.
fn a_sweep_that_removed() -> LandedSweep {
    return LandedSweep {
        landed_branch: String::from("main"),
        removed: vec![RemovedWorktree {
            worktree: PathBuf::from("/a worktree/with a space"),
            branch: String::from("refs/heads/feature"),
            past_programs: Vec::new(),
        }],
        ..LandedSweep::default()
    };
}

#[test]
fn a_removed_worktree_is_named_with_its_branch_and_what_it_kept() {
    let lines: Vec<String> = landed_sweep_lines(&a_sweep_that_removed());
    assert_eq!(lines.len(), 1, "{lines:?}");
    let line: &str = lines[0].as_str();
    assert!(line.contains("/a worktree/with a space"), "{line}");
    assert!(line.contains("refs/heads/feature"), "{line}");
    assert!(line.contains("is now on main"), "{line}");
    assert!(line.contains("the branch stays"), "{line}");
    assert!(
        line.contains("what frees the space its snapshot held"),
        "{line}"
    );
}

/// What:
///  The line about a removal says a directory Git ignores went with it unread.
/// Why:
///   `worktree_landed_ignored_files.rs` never reads an ignored directory,
///  so whatever a person kept inside one is not in the worktree the merge ran in,
///  and a line that speaks only about the ignored files reads as if all of that state is safe elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(landedSweepLines(aSweepThatRemoved())[0]).toContain('A directory Git ignores went with it unread');
/// ```
#[test]
fn a_removed_worktree_says_an_ignored_directory_went_unread() {
    let lines: Vec<String> = landed_sweep_lines(&a_sweep_that_removed());
    let line: &str = lines[0].as_str();
    assert!(line.contains("ignored files there went with it"), "{line}");
    assert!(
        line.contains("A directory Git ignores went with it unread"),
        "{line}"
    );
    assert!(line.contains("anything you kept inside one"), "{line}");
}

/// What:
///  A worktree whose removal the merge handed to the commit service is named with where its outcome is read.
/// Why:
///  The removal is Git's own reading of every tracked file there and finishes after the merge,
///  so a person whose worktree is still there at the prompt must read where the answer will stand
///  and that the worktree may stay because Git kept it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(landedSweepLines(aSweepThatHandedOneOver())[0]).toContain('handed the removal of the worktree');
/// ```
/// What:
///  A removal that went on past a listed program says so in a line of its own,
///  naming the program as the kernel shows it,
///  and never says the program is outside the worktree.
/// Why:
///  The owner's answer of 2026-12-04:
///  the notice names the program and says the removal went on past a listed program
///  (issue 6321),
///  and the answer of 2026-11-15 is that the gap is said in those words rather than by calling such a process outside.
///  What the list gives up is in the same line,
///  so a person whose program really worked there reads what it cost.
#[test]
fn a_removal_that_went_past_a_listed_program_names_it_and_says_so() {
    let sweep: LandedSweep = LandedSweep {
        landed_branch: String::from("main"),
        removed: vec![RemovedWorktree {
            worktree: PathBuf::from("/a worktree/locked"),
            branch: String::from("refs/heads/feature"),
            past_programs: vec![String::from("kscreenlocker_g")],
        }],
        ..LandedSweep::default()
    };
    let lines: Vec<String> = landed_sweep_lines(&sweep);
    assert_eq!(lines.len(), 2, "{lines:?}");
    let line: &str = lines[1].as_str();
    assert!(line.contains("named `kscreenlocker_g`"), "{line}");
    assert!(line.contains("/a worktree/locked"), "{line}");
    assert!(
        line.contains("went on past a listed program"),
        "the line says what the removal did: {line}"
    );
    assert!(
        line.contains("A listed program that really works there loses that folder"),
        "the line says what the list costs: {line}"
    );
    assert!(
        !line.contains("is outside"),
        "the line never says the program is outside the worktree: {line}"
    );
}

#[test]
fn a_handed_over_removal_is_named_with_the_record_its_outcome_stands_in() {
    let sweep: LandedSweep = LandedSweep {
        landed_branch: String::from("main"),
        handed_over: vec![HandedOverWorktree {
            worktree: PathBuf::from("/a worktree/with a space"),
            branch: String::from("refs/heads/feature"),
            record: WorkItem {
                kind: WorkKind::SubvolumeDelete,
                repository: PathBuf::from("/a worktree"),
                git_dir: PathBuf::from("/the repository/.git"),
                branch_ref: String::from(
                    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::WORKTREE_REMOVAL_REFERENCE,
                ),
                oid: String::from("0".repeat(40)),
                parent: String::from("/a worktree/with a space"),
                created: String::from("2026-01-01T00:00:00+00:00"),
                tries: 0,
                transport: false,
            },
            past_programs: Vec::new(),
        }],
        ..LandedSweep::default()
    };
    let lines: Vec<String> = landed_sweep_lines(&sweep);
    assert_eq!(lines.len(), 1, "{lines:?}");
    let line: &str = lines[0].as_str();
    assert!(line.contains("/a worktree/with a space"), "{line}");
    assert!(line.contains("refs/heads/feature"), "{line}");
    assert!(line.contains("is now on main"), "{line}");
    assert!(line.contains("the commit service"), "{line}");
    assert!(line.contains("The branch stays"), "{line}");
    let work: String = crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_acceptable_records_and_claims::work_directory(
        std::path::Path::new("/the repository/.git"),
    )
    .display()
    .to_string();
    assert!(
        line.contains(work.as_str()),
        "the work directory the outcome is read in is named: {line}"
    );
    assert!(
        line.contains("subvolume-delete-"),
        "and the record's own name: {line}"
    );
    assert!(
        line.contains("`done` under it means the worktree is gone"),
        "{line}"
    );
    assert!(line.contains("`failed` means it was kept"), "{line}");
    assert!(
        line.contains("the reason on your next command's standard error"),
        "{line}"
    );
    assert!(
        line.contains("git worktree remove -- '/a worktree/with a space'"),
        "{line}"
    );
}

#[test]
fn a_kept_worktree_is_named_with_its_reason_and_the_command_that_removes_it() {
    let sweep: LandedSweep = LandedSweep {
        landed_branch: String::from("main"),
        kept: vec![KeptWorktree {
            worktree: PathBuf::from("/a worktree/busy"),
            branch: String::from("refs/heads/feature"),
            why: String::from("process 4242 is working in it"),
        }],
        ..LandedSweep::default()
    };
    let lines: Vec<String> = landed_sweep_lines(&sweep);
    assert_eq!(lines.len(), 1, "{lines:?}");
    let line: &str = lines[0].as_str();
    assert!(
        line.contains("left the worktree /a worktree/busy in place"),
        "{line}"
    );
    assert!(line.contains("process 4242 is working in it"), "{line}");
    assert!(
        line.contains("git worktree remove -- '/a worktree/busy'"),
        "the command is quoted for a shell: {line}"
    );
}

/// What:
///  A worktree whose removal refused is named with the report that clears the way,
///  and never with the command that would refuse the same way again.
/// Why:
///   A refusal names its own way forward
///  (a nested worktree is removed before the one that holds it,
/// a pool of snapshots is taken first),
///  and the line the sweep prints for a kept worktree appended
/// `git worktree remove <path>`,
/// which for those states is the command that just refused,
/// so a person reading it
///  would run it and read the same refusal.
#[test]
fn a_worktree_whose_removal_refused_names_the_report_and_not_the_command_that_refused() {
    let sweep: LandedSweep = LandedSweep {
        landed_branch: String::from("main"),
        refused: vec![KeptWorktree {
            worktree: PathBuf::from("/a worktree/holder"),
            branch: String::from("refs/heads/feature"),
            why: String::from(
                "the worktree /a worktree/holder holds the linked worktree /a worktree/holder/inner, and nothing was removed: remove it first, with `git worktree remove -- /a worktree/holder/inner`",
            ),
        }],
        ..LandedSweep::default()
    };
    let lines: Vec<String> = landed_sweep_lines(&sweep);
    assert_eq!(lines.len(), 1, "{lines:?}");
    let line: &str = lines[0].as_str();
    assert!(
        line.contains("left the worktree /a worktree/holder in place"),
        "{line}"
    );
    assert!(line.contains("nothing there was removed"), "{line}");
    assert!(
        line.contains("the linked worktree /a worktree/holder/inner"),
        "the report that clears the way is there: {line}"
    );
    assert!(
        !line.contains("git worktree remove -- '/a worktree/holder'"),
        "and not the command that refused: {line}"
    );
}

#[test]
fn an_unproven_worktree_says_the_ignored_files_may_be_the_persons() {
    let sweep: LandedSweep = LandedSweep {
        landed_branch: String::from("main"),
        unproven: vec![UnprovenWorktree {
            worktree: PathBuf::from("/a worktree/theirs"),
            branch: String::from("refs/heads/feature"),
        }],
        ..LandedSweep::default()
    };
    let lines: Vec<String> = landed_sweep_lines(&sweep);
    assert_eq!(lines.len(), 1, "{lines:?}");
    let line: &str = lines[0].as_str();
    assert!(line.contains("/a worktree/theirs"), "{line}");
    assert!(line.contains("may be yours"), "{line}");
    assert!(
        line.contains("git worktree remove -- '/a worktree/theirs'"),
        "{line}"
    );
}

#[test]
fn a_sweep_that_looked_at_nothing_says_why() {
    let sweep: LandedSweep = LandedSweep {
        landed_branch: String::from("main"),
        failed: Some(String::from("Git cannot list the branches")),
        ..LandedSweep::default()
    };
    let lines: Vec<String> = landed_sweep_lines(&sweep);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains("no landed worktree was looked at"),
        "{}",
        lines[0]
    );
    assert!(
        lines[0].contains("Git cannot list the branches"),
        "{}",
        lines[0]
    );
}

#[test]
fn a_commit_a_removal_would_have_deleted_is_said_before_the_removal() {
    let sweep: LandedSweep = LandedSweep {
        landed_branch: String::from("main"),
        kept_commits: vec![String::from(
            "the commit abcdef is held behind a lock and is kept at `refs/cli-git/kept/7`",
        )],
        removed: vec![RemovedWorktree {
            worktree: PathBuf::from("/a worktree/held"),
            branch: String::from("refs/heads/feature"),
            past_programs: Vec::new(),
        }],
        ..LandedSweep::default()
    };
    let lines: Vec<String> = landed_sweep_lines(&sweep);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(
        lines[0].starts_with("monochromatic-git-policy-cli: the commit abcdef"),
        "{}",
        lines[0]
    );
    assert!(lines[0].contains("refs/cli-git/kept/7"), "{}", lines[0]);
    assert!(
        lines[1].contains("removed the worktree /a worktree/held"),
        "{}",
        lines[1]
    );
}

#[test]
fn a_sweep_with_nothing_to_say_prints_nothing() {
    let sweep: LandedSweep = LandedSweep {
        landed_branch: String::from("main"),
        ..LandedSweep::default()
    };
    assert!(
        landed_sweep_lines(&sweep).is_empty(),
        "a merge that landed no branch of this program says nothing"
    );
    assert!(!landed_sweep_lines(&a_sweep_that_removed()).is_empty());
}
