//! What:
//!  The controls of the line a bound slot's removal says before it runs:
//!  the order of the line and the removal,
//!  and a terminal that refuses the line.
//! Why:
//!  The order is the whole of what this file owes a person,
//!  and a closed terminal is the case that would otherwise keep a removal from
//!  running,
//!  so each is held here rather than argued from the source.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sink = new SharedSink(); const answer = sayThenRunTheRemoval({ said, saidTo: sink, theRemoval });
//! expect(seenAtTheRemoval).toBe(said);
//! ```

use super::{
    TheOpeningLinesArm,
    TheRemovalSaidBeforeItRuns,
    TheRemovalsOpeningLine,
    say_then_run_the_removal,
    the_opening_line,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_notice_sinks::{
    AStreamThatRefusesEveryByte,
    SharedSink,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_command_path::{
    REMOVED_EXIT_CODE,
    TheRemovalAnswer,
};
use std::cell::RefCell;
use std::os::fd::AsRawFd;
use std::os::fd::FromRawFd;
use std::path::Path;
use std::time::Duration;

/// The line a control says,
/// which is the release's own opening words,
/// so a reader of the control reads the form a person meets.
const THE_LINE: &str =
    "the removal of `fix-flaky-test` runs here: a whole managed clone is bound to this slot\n";

/// The report the removal a control runs answers with.
const THE_REPORT: &str = "the clone, its snapshots and its records are destroyed\n";

/// What:
///  The line is out before the removal runs,
///  and the removal's own answer is what comes back.
/// Why:
///  A person waiting at a terminal reads the line only if it is written before
///  the work starts,
///  so the control reads what the stream held at the moment the removal was
///  entered.
#[test]
fn the_line_is_out_before_the_removal_runs() {
    let sink: SharedSink = SharedSink::default();
    let mut said_to: SharedSink = sink.clone();
    let seen_at_the_removal: RefCell<String> = RefCell::new(String::new());
    let answer: TheRemovalAnswer = say_then_run_the_removal(TheRemovalSaidBeforeItRuns {
        said: THE_LINE,
        said_to: &mut said_to,
        the_removal: &|| {
            *seen_at_the_removal.borrow_mut() = sink.text();
            return TheRemovalAnswer {
                lines: String::from(THE_REPORT),
                code: REMOVED_EXIT_CODE,
            };
        },
    });
    assert_eq!(
        seen_at_the_removal.into_inner().as_str(),
        THE_LINE,
        "the line the person reads stood in the stream before the removal was entered"
    );
    assert_eq!(answer.lines, THE_REPORT, "the removal's own report travels");
    assert_eq!(
        answer.code, REMOVED_EXIT_CODE,
        "the removal's own status travels"
    );
    assert_eq!(
        sink.text().as_str(),
        THE_LINE,
        "the line is written once, and nothing else was written to the stream"
    );
}

/// What:
///  A terminal that refuses the line keeps no removal from running,
///  and the refusal itself is not reported as the removal's answer.
/// Why:
///  A closed terminal is not a reason to keep a person's removal from running,
///  which is the rule every notice of this crate follows.
#[test]
fn a_terminal_that_refuses_the_line_still_lets_the_removal_run() {
    let mut refusing: AStreamThatRefusesEveryByte = AStreamThatRefusesEveryByte;
    let ran: RefCell<bool> = RefCell::new(false);
    let answer: TheRemovalAnswer = say_then_run_the_removal(TheRemovalSaidBeforeItRuns {
        said: THE_LINE,
        said_to: &mut refusing,
        the_removal: &|| {
            *ran.borrow_mut() = true;
            return TheRemovalAnswer {
                lines: String::from(THE_REPORT),
                code: REMOVED_EXIT_CODE,
            };
        },
    });
    assert!(
        ran.into_inner(),
        "the removal runs although the terminal refused the line"
    );
    assert_eq!(answer.lines, THE_REPORT, "the removal's own report travels");
}

/// What:
///  The live line says that the removal runs,
///  that Git does not,
///  what this command's force count does with a holder,
///  how many forces this command carried,
///  and where a person reads what that count passes,
///  and the refused line says the pool is the caller's own answer and removes nothing.
/// Why:
///  The line is what tells a person which of the two arms they met,
///  and it is the only place the force count a person typed is said back to them,
///  so a control holds what each arm says rather than the code holding it alone.
///  The line promises nothing of what a count passes:
///  `SPEC.md`'s count passage and the `README.md` passage it names say what each count passes,
///  and issue 6673 records a refusal that stands under two forces,
///  so the line names that passage instead of promising a pass itself,
///  and this control refuses the promise `2154b865e2` removed.
///  The sentence about holders is the count's own:
///  two forces hand a holder to the forced arm and a smaller count does not,
///  which is what this build does and what the record's force passage states.
#[test]
fn each_arm_says_what_it_promises() {
    let target: &Path = Path::new("/repo/.claude/worktrees/fix-flaky-test");
    let live: String = the_opening_line(&TheRemovalsOpeningLine {
        target,
        plan: None,
        forces: 2,
        arm: TheOpeningLinesArm::Live,
    });
    for said in [
        "runs here: a whole managed clone is bound to this slot",
        "Git does not run",
        "Two forces ask the forced removal to end the holders",
        "through each holder's own pin",
        "the lowest-numbered task of that namespace this account may read",
        "is named by no read of this release and is ended by no count",
        "`2` force(s) were counted in the words",
        "which refusals this release's count passes and which issues still stand open against the rest",
    ] {
        assert!(live.contains(said), "the live line says {said}: {live}");
    }
    // What: a command carrying one force is told the smaller count ends no holder.
    // Why:  the line is the only place a person reads what the count they typed does with a holder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theOpeningLine({ forces: 1 })).toContain('fewer than two forces were given');
    // ```
    let one_force: String = the_opening_line(&TheRemovalsOpeningLine {
        target,
        plan: None,
        forces: 1,
        arm: TheOpeningLinesArm::Live,
    });
    for said in [
        "This removal ends no holder, because fewer than two forces were given",
        "`1` force(s) were counted in the words",
    ] {
        assert!(
            one_force.contains(said),
            "the live line at one force says {said}: {one_force}"
        );
    }
    assert!(
        !live.contains("where two pass every refusal the removal has"),
        "the live line promises nothing of what a count passes: {live}"
    );
    let plan: &Path =
        Path::new("/repo/.git/monochromatic-git-policy-cli/clone-destruction-plans/1234");
    let live_again: String = the_opening_line(&TheRemovalsOpeningLine {
        target,
        plan: Some(plan),
        forces: 0,
        arm: TheOpeningLinesArm::Live,
    });
    assert!(
        live_again.contains(plan.display().to_string().as_str()),
        "the live line names the plan this run resumes: {live_again}"
    );
    assert!(
        live_again.contains("so this run resumes it"),
        "the live line says the run resumes that plan: {live_again}"
    );
    let refused: String = the_opening_line(&TheRemovalsOpeningLine {
        target,
        plan: None,
        forces: 0,
        arm: TheOpeningLinesArm::Refused,
    });
    for said in [
        "is refused: a whole managed clone is bound to this slot",
        "The pool here is the caller's own answer and not this machine's device",
        "nothing was removed and Git did not run",
    ] {
        assert!(
            refused.contains(said),
            "the refused line says {said}: {refused}"
        );
    }
}

/// How long the child of the stalled-reader control may take to hand its removal in,
/// in seconds' worth.
/// Why:
///  The body it runs writes on a thread that waits for a reader,
///  so a body that waited there would hold the child and never reach its removal;
///  the child is this control's own process and the runner ends it at this bound
///  (`monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process`),
///  which turns a wait with no end into a failed control that names it.
const STALLED_READER_DEADLINE: Duration = Duration::from_secs(10);

/// What:
///  A reader that stopped draining the terminal keeps no removal from running.
/// Why:
///  A `write_all` on a pipe or a terminal nobody drains waits in the kernel with no end,
///  so a removal that said its line there would wait before it did anything,
///  which is the wait the alpha.55 read's L7 named once the release began saying the line
///  before the work.
///  The body runs in a child of its own,
///  because the wait it plants has no end in the process that makes it,
///  and the child's deadline ends that wait and names this control instead of holding the run.
#[test]
fn a_reader_that_stopped_draining_keeps_no_removal_from_running() {
    // What: The pipe the child's standard error is, full of bytes this control never reads.
    // Why:  A pipe full to its capacity is the shape a person's stalled terminal has, so the child's write waits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [reads, writes] = aFullPipeNobodyReads();
    // ```
    let (reads, writes): (std::os::fd::OwnedFd, std::os::fd::OwnedFd) = a_full_pipe_nobody_reads();
    let _output: std::process::Output = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::passed(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test: "extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_said_before_it_runs::tests::a_reader_that_stopped_draining_still_lets_the_removal_run",
            ignored: true,
            deadline: STALLED_READER_DEADLINE,
            standard_error: std::process::Stdio::from(writes),
            ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        },
    );
    // The read end is dropped here, after the child ended, and no byte of the pipe was ever read.
    drop(reads);
}

/// What:
///  A pipe filled to its whole capacity,
///  with its write end handed back and its read end kept here and never read.
/// Why:
///  A write into this pipe waits in the kernel for room,
///  which is what a terminal whose reader stopped draining does to a command,
///  and the write end is the child's standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [read, write] = pipe(); setNonBlocking(write); while (write(write, block) === block.length) {} setBlocking(write); return [read, write];
/// ```
fn a_full_pipe_nobody_reads() -> (std::os::fd::OwnedFd, std::os::fd::OwnedFd) {
    let mut ends: [libc::c_int; 2] = [0; 2];
    // SAFETY: `pipe2` fills the two integers it is given, and nothing else owns them.
    let made: libc::c_int = unsafe { libc::pipe2(ends.as_mut_ptr(), libc::O_CLOEXEC) };
    assert_eq!(made, 0, "a pipe for the control's reader");
    // SAFETY: `pipe2` made both descriptors here, and neither number is used again.
    let (read_end, write_end): (std::os::fd::OwnedFd, std::os::fd::OwnedFd) = unsafe {
        (
            std::os::fd::OwnedFd::from_raw_fd(ends[0]),
            std::os::fd::OwnedFd::from_raw_fd(ends[1]),
        )
    };
    let descriptor: std::os::fd::RawFd = write_end.as_raw_fd();
    // SAFETY: `F_GETFL` reads the descriptor's flags and writes nothing into this process.
    let flags: libc::c_int = unsafe { libc::fcntl(descriptor, libc::F_GETFL) };
    // The fill asks for room instead of waiting for it, because this control is the wait's opposite.
    assert_eq!(
        unsafe { libc::fcntl(descriptor, libc::F_SETFL, flags | libc::O_NONBLOCK) },
        0,
        "the pipe's writing end takes the non-blocking flag"
    );
    let block: [u8; 4096] = [b'p'; 4096];
    loop {
        // SAFETY: the buffer is read for its own length, and the descriptor is open.
        let written: libc::ssize_t =
            unsafe { libc::write(descriptor, block.as_ptr().cast(), block.len()) };
        let taken: usize = usize::try_from(written).unwrap_or_default();
        if taken < block.len() {
            break;
        }
    }
    // The blocking pipe comes back, so the command's own write waits for a reader that never comes.
    assert_eq!(
        unsafe { libc::fcntl(descriptor, libc::F_SETFL, flags) },
        0,
        "the pipe's writing end takes the flags it had"
    );
    return (read_end, write_end);
}

/// What:
///  The body of the control above,
///  run only in a child of its own:
///  the stream is the crate's own notice stream of this process's standard error,
///  which is a pipe full of bytes nobody reads in this child,
///  so the removal it hands in runs and answers only if the wall that write meets is the
///  stream's own ceiling and not a write on this thread.
/// Why:
///  A pipe full to its capacity is the shape a person's stalled terminal has,
///  and a blocking write into it waits until a reader appears,
///  so only a child with a bound around it can report that wait as a failure.
#[test]
#[ignore = "child process of a_reader_that_stopped_draining_keeps_no_removal_from_running"]
fn a_reader_that_stopped_draining_still_lets_the_removal_run() {
    let ran: RefCell<bool> = RefCell::new(false);
    // What: The crate's own stream of this process's standard error, whose lines a thread of its own writes.
    // Why:  It is what the release hands the call, so the control hands the same thing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notices = new StandardErrorOffTheCallingThread();
    // ```
    let mut notices: crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_off_the_calling_thread::StandardErrorOffTheCallingThread<
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_off_the_calling_thread::StandardErrorHand,
    > = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_off_the_calling_thread::StandardErrorOffTheCallingThread::new();
    let answer: TheRemovalAnswer = say_then_run_the_removal(TheRemovalSaidBeforeItRuns {
        said: THE_LINE,
        said_to: &mut notices,
        the_removal: &|| {
            *ran.borrow_mut() = true;
            return TheRemovalAnswer {
                lines: String::from(THE_REPORT),
                code: REMOVED_EXIT_CODE,
            };
        },
    });
    assert!(
        ran.into_inner(),
        "the removal runs although the terminal stopped draining the line"
    );
    assert_eq!(answer.lines, THE_REPORT, "the removal's own report travels");
}
