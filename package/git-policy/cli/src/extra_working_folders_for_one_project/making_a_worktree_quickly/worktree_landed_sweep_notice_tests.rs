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
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::{
    HandedOverWorktree,
    KeptWorktree,
    LandedSweep,
    RemovedWorktree,
    UnprovenWorktree,
};
/// What:
/// the folder and the process records the reason of a kept line is built from.
/// Why:
///  a control of the line writes the reason the walk would answer,
/// and these are its two types.
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_process_inside_answers::{
    WorkingFolder,
    WorkingProcess,
    WorkingProcesses,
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
///  Held worktrees are one line with their count and the command that lists them.
/// Why:
///  A landed sweep that leaves held worktrees must not print one report per worktree,
///  and `doctor` lists each one and its holders.
#[test]
fn held_worktrees_are_one_line_with_their_count_and_doctor_command() {
    let sweep: LandedSweep = LandedSweep {
        landed_branch: String::from("main"),
        held: 3,
        ..LandedSweep::default()
    };
    let lines: Vec<String> = landed_sweep_lines(&sweep);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("3"), "{lines:?}");
    assert!(lines[0].contains("held worktree"), "{lines:?}");
    assert!(
        lines[0].contains("git monochromatic-git-policy-cli doctor"),
        "{lines:?}"
    );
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
    let work: String = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(std::path::Path::new(
        "/the repository/.git",
    ))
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
    // What: a clone removal carries the add's SHA-256 digest.
    // Why: the merge must tell the owner that this operation includes the clone's own snapshots.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(noticeForClone).toContain('the clone and its snapshots')
    // ```
    let mut managed = sweep;
    managed.handed_over[0].record.oid = "a".repeat(64);
    let notices = landed_sweep_lines(&managed);
    let clone_line = &notices[0];
    assert!(
        clone_line.contains("wholly ignored directories"),
        "{clone_line}"
    );
    assert!(clone_line.contains("git worktree list"), "{clone_line}");
    assert!(
        !clone_line.contains("means the worktree is gone"),
        "{clone_line}"
    );
    assert!(clone_line.contains("ZFS"), "{clone_line}");
    assert!(
        clone_line.contains("the clone and its snapshots"),
        "{clone_line}"
    );
    assert!(clone_line.contains("The branch stays"), "{clone_line}");
    assert!(!clone_line.contains("Git's own reading"), "{clone_line}");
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
///  and the line the sweep prints for a kept worktree appended `git worktree remove <path>`,
/// which for those states is the command that just refused,
/// so a person reading it would run it and read the same refusal.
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
    assert!(
        line.contains("could not verify its creation record"),
        "{line}"
    );
    assert!(line.contains("worktree registration"), "{line}");
    assert!(line.contains("may be yours"), "{line}");
    assert!(!line.contains("nothing records"), "{line}");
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

/// What:
///  The line a sweep prints for a worktree it kept names every process that keeps it,
///  and still ends with the command that removes the worktree by hand.
/// Why:
///  A person reads that line on standard error and decides what to do,
///  and a worktree kept for several processes has to name all of them:
///  a line that named one made a person run the removal command once for each of them.
///  The line is the whole of what a merge's output says about that worktree,
///  so the command that removes it must still be read after the numbers,
///  and the sentence every process shares is said once rather than once for each.
///  The two lines below are the product's:
///  the reason is the walk's own answer for a hidden process,
///  and the frame around it is the sweep's.
#[test]
fn a_kept_line_names_every_process_that_keeps_the_worktree() {
    // What: the reason the walk answers for two processes of this account that hide their working folders.
    // Why:  the line under test carries it, so the control writes the reason the product would.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const two = theReasonForProcessesThatHideTheirFolders([[304653, 'sshd'], [304949, 'native_binary-4']]);
    // ```
    let two: String = the_reason_for_processes_that_hide_their_folders(&[
        (304653, "sshd"),
        (304949, "native_binary-4"),
    ]);
    // What: the one line the sweep prints for a worktree it kept for those two processes.
    // Why:  this is the line a person reads, whole, and the command at its end is the way to remove the worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = landedSweepLines(a_sweep_that_kept(two));
    // ```
    let lines: Vec<String> = landed_sweep_lines(&a_sweep_that_kept(two));
    // What: one line, and it is the whole line the product writes for two processes.
    // Why:  the reason's words, the path, the branch and the removal command are all asserted here together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(lines.length === 1 && lines[0] === TWO_PROCESS_LINE);
    // ```
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0], TWO_PROCESS_LINE, "{}", lines[0]);
    // What: the command that removes the worktree by hand is still the last thing on the line.
    // Why:  a reason long enough to bury it would leave a person without the way to act on it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(lines[0].endsWith('Remove it with `git worktree remove -- /a-fixture/linked` when nothing there is yours.'));
    // ```
    assert!(
        lines[0].ends_with(
            "Remove it with `git worktree remove -- /a-fixture/linked` when nothing there is yours."
        ),
        "the command that removes the worktree is still found at the end: {}",
        lines[0]
    );

    // What: the same line for five processes that hide their folders.
    // Why:  five is the length a rented machine's table reaches, and the reason is unbounded by design.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const five = theReasonForProcessesThatHideTheirFolders([...five...]);
    // ```
    let five: String = the_reason_for_processes_that_hide_their_folders(&[
        (304653, "sshd"),
        (304700, "sshd"),
        (304949, "native_binary-4"),
        (304981, "kscreenlocker_g"),
        (305002, "git_policy_cli-"),
    ]);
    // What: the one line the sweep prints for a worktree kept for those five processes.
    // Why:  every number of the five stands on it, and the sentence they share is said once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fiveLines = landedSweepLines(a_sweep_that_kept(five));
    // ```
    let five_lines: Vec<String> = landed_sweep_lines(&a_sweep_that_kept(five));
    // What: one line, and it is the whole line the product writes for five processes.
    // Why:  the length of the reason is what the shape has to survive, and this asserts the whole of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(fiveLines.length === 1 && fiveLines[0] === FIVE_PROCESS_LINE);
    // ```
    assert_eq!(five_lines.len(), 1, "{five_lines:?}");
    assert_eq!(five_lines[0], FIVE_PROCESS_LINE, "{}", five_lines[0]);
}

/// What:
///  The reason the walk's answer gives for processes of this account that hide their working folders.
/// Why:
///  A control of the sweep's line writes the reason the walk would answer,
///  so the line it reads is the product's own and not a sentence of the control's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theReasonForProcessesThatHideTheirFolders([[304653, 'sshd']]) // the reason's words
/// ```
fn the_reason_for_processes_that_hide_their_folders(given: &[(u32, &str)]) -> String {
    // What: one process record for each number and name the control gives.
    // Why:  the answer the reason is written from is a list of the records the walk makes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const processes: WorkingProcess[] = [];
    // ```
    let mut processes: Vec<WorkingProcess> = Vec::new();
    for (pid, name) in given {
        processes.push(WorkingProcess {
            pid: *pid,
            folder: WorkingFolder::Unreadable,
            name: String::from(*name),
        });
    }
    // What: the answer about those processes, read against a worktree whose making a record names.
    // Why:  that is the usual state of a kept worktree, and it is the one the reason's clause names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { processes, madeTimeKnown: true }.why();
    // ```
    return WorkingProcesses {
        processes,
        made_time_known: true,
    }
    .why();
}

/// What:
///  A sweep that kept one worktree for the reason it is given.
/// Why:
///  A control of the line needs the sweep's own producer and one kept worktree,
///  and nothing else of a sweep takes part in the line it reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// a_sweep_that_kept(why) // a LandedSweep whose kept list holds one worktree
/// ```
fn a_sweep_that_kept(why: String) -> LandedSweep {
    return LandedSweep {
        landed_branch: String::from("main"),
        kept: vec![KeptWorktree {
            worktree: PathBuf::from("/a-fixture/linked"),
            branch: String::from("refs/heads/feature"),
            why,
        }],
        ..LandedSweep::default()
    };
}

/// The whole line the sweep prints for a worktree it kept for two processes that hide their working folders.
/// Why:
///  A control asserts the whole line,
/// because the reason sits inside the sentence a person reads
///  and the command that removes the worktree comes after it.
const TWO_PROCESS_LINE: &str = "monochromatic-git-policy-cli: left the worktree /a-fixture/linked in place, though its branch refs/heads/feature is now on main: process 304653 (sshd) and process 304949 (native_binary-4) belong to this account, and hide their working folders, so the kernel refuses this account every answer that would say where they stand: their working folders, their roots, the programs they run, the files they hold open and their mount namespaces. Nothing the kernel still answers about them shows them outside this worktree, and nothing shows they started before this worktree was made, so they may be working in it. What the kernel does answer is what they run and when they started, and `ps --pid 304653 --format lstart=,args=` and `ps --pid 304949 --format lstart=,args=` show both to a person. End those programs and run the command again; unlocking the screen ends the screen locker. Remove it with `git worktree remove -- /a-fixture/linked` when nothing there is yours.";

/// The whole line the sweep prints for a worktree it kept for five processes that hide their working folders.
/// Why:
///  The length of the reason is what the shape has to survive,
/// and a whole line is the only place to see it.
const FIVE_PROCESS_LINE: &str = "monochromatic-git-policy-cli: left the worktree /a-fixture/linked in place, though its branch refs/heads/feature is now on main: process 304653 (sshd), process 304700 (sshd), process 304949 (native_binary-4), process 304981 (kscreenlocker_g) and process 305002 (git_policy_cli-) belong to this account, and hide their working folders, so the kernel refuses this account every answer that would say where they stand: their working folders, their roots, the programs they run, the files they hold open and their mount namespaces. Nothing the kernel still answers about them shows them outside this worktree, and nothing shows they started before this worktree was made, so they may be working in it. What the kernel does answer is what they run and when they started, and `ps --pid 304653 --format lstart=,args=`, `ps --pid 304700 --format lstart=,args=`, `ps --pid 304949 --format lstart=,args=`, `ps --pid 304981 --format lstart=,args=` and `ps --pid 305002 --format lstart=,args=` show both to a person. End those programs and run the command again; unlocking the screen ends the screen locker. Remove it with `git worktree remove -- /a-fixture/linked` when nothing there is yours.";
