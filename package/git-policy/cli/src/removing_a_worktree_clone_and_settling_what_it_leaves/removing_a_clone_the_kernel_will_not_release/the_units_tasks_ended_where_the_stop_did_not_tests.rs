//! What:
//!  Controls for the stop's fallback:
//!  each of the three states the manager's stop is answered with ends the unit's tasks through the signal stage,
//!  the read of the unit is taken once after the last signal,
//!  an ending the table gives another kind is refused and nothing is signalled,
//!  a list past one act's bound is refused whole,
//!  and the fallback serves the locked row's ending and no other.
//! Why:
//!  The fallback is the one place a locked holder's tasks are signalled,
//!  so a control that showed the stage working for another kind would not show this route,
//!  and a control that showed the stage alone would not show that the row's gate admits it.
//!  Every task here is a child this control started and ends itself
//!  (`AGENTS.md`,
//!  "Own every child,
//!  end it on every path").
//!  Never part of the release executable.

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_service_unit_stopped_through_the_accounts_manager::{
    TheUnitsStop,
    UnitNotStopped,
};
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_units_state_after_the_last_signal::TheUnitsStateAfterTheLastSignal;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::spawn_owned_quiet;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::{
    Blocker,
    EndResult,
    MOST_BLOCKERS_ONE_ACT_HOLDS,
    SignalStage,
    TheRequestThatEndsHolders,
    end_the_holders_the_request_names,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::TimeoutWindow;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::{
    Ending,
    HolderKind,
    THE_KINDS,
    ending_of,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_preflight::AHolderProvedEndable;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_units_tasks_ended_where_the_stop_did_not::*;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner;
use std::cell::Cell;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Child;
use std::time::Duration;

/// The unit these controls' answers are about,
/// as the manager spells it.
const UNIT: &str = "forced-act-fallback.service";

/// The unit's own control-group path,
/// as a task's line would print it.
const CGROUP: &str =
    "/user.slice/user-0.slice/user@0.service/app.slice/forced-act-fallback.service";

/// The mount namespace's kernel identity the answer carries,
/// which no read here makes.
const NAMESPACE: &str = "mnt:[4026532001]";

/// The bit `SIGTERM` (15) occupies in the kernel's ignored-signal mask,
/// which a body that installs `trap '' TERM` sets and the kernel keeps across `exec`.
const ASKS_BIT: u64 = 1 << (15 - 1);

/// What:
///  How long a control waits for a child the stage ended,
///  as a `Duration` (the sibling a reader might expect is a plain count of seconds,
///  `u64`).
/// Why:
///  A child the stage asked or killed ends at once on this machine,
///  and the window the stage itself keeps is 120 ms to leave on the ask and 10 ms after the kill
///  (`a_short_window`),
///  so this bound is far past the work it waits for while a child the kernel holds still fails the control
///  rather than holding the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TWO_SECONDS = 2_000; // ms
/// ```
const TWO_SECONDS: Duration = Duration::from_secs(2);

/// A short window these controls run with,
/// because a control must not spend the shipped wait.
fn a_short_window() -> TimeoutWindow {
    return TimeoutWindow::at(Duration::from_millis(120), Duration::from_millis(10));
}

/// What:
///  Start one child that runs `body` under `sh -c`,
///  quiet,
///  and answer its blocker and the child itself.
/// Why:
///  The stage signals a task by the pair a pin is taken with,
///  and the child is the control's own to end,
///  so a failing assertion cannot leave a `sleep` behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [blocker, child] = startAChild('exec sleep 30');
/// ```
fn start_a_child(body: &str) -> (Blocker, Child) {
    // What: the command the child is, with its own body and no inherited output.
    // Why:  nothing reads this child's output, and a stream left open holds the run's pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command('sh').arg('-c').arg(body);
    // ```
    let mut command: std::process::Command = std::process::Command::new("sh");
    command.arg("-c").arg(body);
    let child: Child = spawn_owned_quiet(&mut command).expect("a child starts");
    own_the_child_group(&child);
    let pid: i32 = i32::try_from(child.id()).expect("a child's number fits");
    let blocker: Blocker = Blocker::read(pid).expect("the new child has a record");
    if body.contains("trap") {
        wait_until_the_ask_is_ignored(pid);
    }
    return (blocker, child);
}

/// What:
///  Wait,
///  bounded,
///  until the child's own `SIGTERM` disposition is the ignore its body installs,
///  read from the kernel's own mask.
/// Why:
///  A stage that signalled the child in the instant after its start would meet the
///  kernel's default disposition rather than the one the body set,
///  and the control would pass for the wrong reason.
///  The pause is bounded because a body that never installs it must fail the control rather than hang it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitUntilTheAskIsIgnored(pid);   // bounded: the SigIgn mask holds bit 15
/// ```
fn wait_until_the_ask_is_ignored(pid: i32) {
    let deadline: std::time::Instant = std::time::Instant::now() + Duration::from_secs(20);
    loop {
        let text: String =
            std::fs::read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
        let ignores: bool = text
            .lines()
            .find(|line| return line.starts_with("SigIgn:"))
            .is_some_and(|line| {
                let mask: u64 =
                    u64::from_str_radix(line.trim_start_matches("SigIgn:").trim(), 16).unwrap_or(0);
                return (mask & ASKS_BIT) != 0;
            });
        if ignores {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the child {pid} never installed the disposition this control needs"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// What:
///  The stop's own view of the unit,
///  which every answer here is about.
/// Why:
///  The fallback names the unit in its refusal and carries the namespace's identity,
///  so one value keeps a control's answer and its unit together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const the = { unit: UNIT, cgroup: CGROUP, tasksCgroup, namespace, identity: NAMESPACE };
/// ```
fn the_units_stop<'a>(
    tasks_cgroup: &'a Path,
    namespace: &'a Path,
) -> TheUnitsStop<'a> {
    return TheUnitsStop {
        unit: UNIT,
        cgroup: CGROUP,
        tasks_cgroup,
        namespace,
        identity: NAMESPACE,
    };
}

/// What:
///  The two paths one child's own control-group file and namespace are read at.
/// Why:
///  The stop's shape names them even where the fallback does not read them,
///  so a control hands real paths of the child it started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const paths = childPaths(pid); // [`/proc/${pid}/cgroup`, `/proc/${pid}/ns/mnt`]
/// ```
fn child_paths(pid: i32) -> (PathBuf, PathBuf) {
    return (
        PathBuf::from(format!("/proc/{pid}/cgroup")),
        PathBuf::from(format!("/proc/{pid}/ns/mnt")),
    );
}

/// What:
///  The group a child leads,
///  registered so that a child a stage only half ended,
///  or a `sleep` its shell started,
///  dies with this test thread.
/// Why:
///  `spawn_owned` writes a group down only when the caller does not keep the `Child` it answers,
///  and these controls keep theirs to reap it,
///  so the registration is this control's own line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ownTheChildGroup(child);   // the thread's fixtures kill the group however the test ends
/// ```
fn own_the_child_group(child: &Child) {
    test_process_owner::own_group(child);
}

/// The three states the design names are three words,
/// and the stop's four answers map onto them:
/// a bus that could not be reached is a stop that was refused.
#[test]
fn the_three_states_the_design_names_are_three_words() {
    let refused: UnitNotStopped = UnitNotStopped::TheStopRefused {
        unit: String::from(UNIT),
        said: String::from("the manager answered org.freedesktop.systemd1.NoSuchUnit: gone"),
    };
    let unreachable: UnitNotStopped = UnitNotStopped::TheBusRefused {
        said: String::from("the session bus could not be reached: Connection refused"),
    };
    let stayed: UnitNotStopped = UnitNotStopped::TheUnitStayed {
        unit: String::from(UNIT),
        said: String::from("a task is still in the unit's control group when the wait ends"),
    };
    let came_back: UnitNotStopped = UnitNotStopped::TheUnitCameBack {
        unit: String::from(UNIT),
        said: String::from("the manager reports the unit active again"),
    };
    assert_eq!(
        WhyTheStopDidNotEndIt::of_the_stops_answer(&refused),
        WhyTheStopDidNotEndIt::TheStopWasRefused
    );
    assert_eq!(
        WhyTheStopDidNotEndIt::of_the_stops_answer(&unreachable),
        WhyTheStopDidNotEndIt::TheStopWasRefused
    );
    assert_eq!(
        WhyTheStopDidNotEndIt::of_the_stops_answer(&stayed),
        WhyTheStopDidNotEndIt::TheUnitStayed
    );
    assert_eq!(
        WhyTheStopDidNotEndIt::of_the_stops_answer(&came_back),
        WhyTheStopDidNotEndIt::TheUnitCameBack
    );
    let words: [&str; 3] = [
        WhyTheStopDidNotEndIt::TheStopWasRefused.word(),
        WhyTheStopDidNotEndIt::TheUnitStayed.word(),
        WhyTheStopDidNotEndIt::TheUnitCameBack.word(),
    ];
    assert_eq!(
        words,
        [
            "the-stop-was-refused",
            "the-unit-stayed",
            "the-unit-came-back"
        ]
    );
}

/// A stop the manager refused ends the unit's task through the stage,
/// and the answer says which state it met.
#[test]
fn a_stop_that_was_refused_ends_the_units_task() {
    let (blocker, child) = start_a_child("exec sleep 30");
    let (tasks_cgroup, namespace): (PathBuf, PathBuf) = child_paths(blocker.pid);
    let the: TheUnitsStop<'_> = the_units_stop(tasks_cgroup.as_path(), namespace.as_path());
    let answer: UnitNotStopped = UnitNotStopped::TheStopRefused {
        unit: String::from(UNIT),
        said: String::from("the manager answered org.freedesktop.systemd1.NoSuchUnit: no unit"),
    };
    let tasks: [Blocker; 1] = [blocker];
    let fallback: TheStopsFallback = end_the_units_tasks(TheFallbacksWork {
        the: &the,
        answer: &answer,
        ending: THE_FALLBACKS_ENDING,
        tasks: tasks.as_slice(),
        window: a_short_window(),
        wait: std::thread::sleep,
        caller_alive: || return true,
        read_the_state: |_stage: &SignalStage| {
            return TheUnitsStateAfterTheLastSignal::TheManagerHoldsNoUnit;
        },
    })
    .expect("the locked row's own ending runs");
    assert_eq!(fallback.met, WhyTheStopDidNotEndIt::TheStopWasRefused);
    assert_eq!(fallback.said, answer.said());
    assert_eq!(fallback.stage.endings.len(), 1);
    assert_eq!(fallback.stage.endings[0].1, EndResult::ExitedAfterTheAsk);
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(child, TWO_SECONDS);
}

/// A unit whose task is still there past the stop ends that task,
/// and the answer names the task that stayed.
#[test]
fn a_task_that_stayed_past_the_stop_is_ended_by_the_kill() {
    let (blocker, child) = start_a_child("trap '' TERM; exec /bin/sleep 5");
    let (tasks_cgroup, namespace): (PathBuf, PathBuf) = child_paths(blocker.pid);
    let the: TheUnitsStop<'_> = the_units_stop(tasks_cgroup.as_path(), namespace.as_path());
    let answer: UnitNotStopped = UnitNotStopped::TheUnitStayed {
        unit: String::from(UNIT),
        said: String::from("a task is still in the unit's control group when the wait ends"),
    };
    let tasks: [Blocker; 1] = [blocker];
    let fallback: TheStopsFallback = end_the_units_tasks(TheFallbacksWork {
        the: &the,
        answer: &answer,
        ending: THE_FALLBACKS_ENDING,
        tasks: tasks.as_slice(),
        window: a_short_window(),
        wait: std::thread::sleep,
        caller_alive: || return true,
        read_the_state: |_stage: &SignalStage| {
            return TheUnitsStateAfterTheLastSignal::TheManagerHoldsNoUnit;
        },
    })
    .expect("the locked row's own ending runs");
    assert_eq!(fallback.met, WhyTheStopDidNotEndIt::TheUnitStayed);
    assert_eq!(fallback.stage.endings[0].1, EndResult::Killed);
    assert_eq!(fallback.stage.killed(), 1);
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(child, TWO_SECONDS);
}

/// A unit that is active again has the task it came back with ended,
/// and the answer names that state rather than a refusal.
#[test]
fn a_unit_that_came_back_has_the_task_it_holds_ended() {
    let (blocker, child) = start_a_child("exec sleep 30");
    let (tasks_cgroup, namespace): (PathBuf, PathBuf) = child_paths(blocker.pid);
    let the: TheUnitsStop<'_> = the_units_stop(tasks_cgroup.as_path(), namespace.as_path());
    let answer: UnitNotStopped = UnitNotStopped::TheUnitCameBack {
        unit: String::from(UNIT),
        said: String::from("the manager reports the unit active again"),
    };
    let tasks: [Blocker; 1] = [blocker];
    let fallback: TheStopsFallback = end_the_units_tasks(TheFallbacksWork {
        the: &the,
        answer: &answer,
        ending: THE_FALLBACKS_ENDING,
        tasks: tasks.as_slice(),
        window: a_short_window(),
        wait: std::thread::sleep,
        caller_alive: || return true,
        read_the_state: |_stage: &SignalStage| {
            return TheUnitsStateAfterTheLastSignal::TheUnitIsActiveAgain {
                state: String::from("active"),
            };
        },
    })
    .expect("the locked row's own ending runs");
    assert_eq!(fallback.met, WhyTheStopDidNotEndIt::TheUnitCameBack);
    assert_eq!(
        fallback.after,
        TheUnitsStateAfterTheLastSignal::TheUnitIsActiveAgain {
            state: String::from("active"),
        }
    );
    assert_eq!(fallback.stage.endings[0].1, EndResult::ExitedAfterTheAsk);
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(child, TWO_SECONDS);
}

/// The read of the unit is taken once,
/// after the stage's last signal,
/// and it is handed the stage the answer carries.
#[test]
fn the_units_read_is_taken_once_after_the_stage() {
    let (blocker, child) = start_a_child("trap '' TERM; exec /bin/sleep 5");
    let (tasks_cgroup, namespace): (PathBuf, PathBuf) = child_paths(blocker.pid);
    let the: TheUnitsStop<'_> = the_units_stop(tasks_cgroup.as_path(), namespace.as_path());
    let answer: UnitNotStopped = UnitNotStopped::TheUnitStayed {
        unit: String::from(UNIT),
        said: String::from("the holder's mount namespace is still there when the wait ends"),
    };
    // What: how many times the control's read ran, which must be once.
    // Why:  the settled state is one read, and a second would be an act the answer does not name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reads = 0;
    // ```
    let reads: Cell<u32> = Cell::new(0);
    let tasks: [Blocker; 1] = [blocker];
    let fallback: TheStopsFallback = end_the_units_tasks(TheFallbacksWork {
        the: &the,
        answer: &answer,
        ending: THE_FALLBACKS_ENDING,
        tasks: tasks.as_slice(),
        window: a_short_window(),
        wait: std::thread::sleep,
        caller_alive: || return true,
        read_the_state: |stage: &SignalStage| {
            reads.set(reads.get() + 1);
            // What: the stage handed to the read, which is the one the signals already ran through.
            // Why:  a read taken before the last signal would be handed an empty stage, and this line says it was not.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (stage.endings.length !== 1) throw new Error('the read came before the stage');
            // ```
            assert_eq!(
                stage.endings.len(),
                1,
                "the read is handed the stage after the signals: {stage:?}"
            );
            return TheUnitsStateAfterTheLastSignal::TheUnitIsNotActiveAgain {
                state: String::from("inactive"),
            };
        },
    })
    .expect("the locked row's own ending runs");
    assert_eq!(reads.get(), 1, "the unit is read once");
    assert_eq!(fallback.stage.endings[0].1, EndResult::Killed);
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(child, TWO_SECONDS);
}

/// An ending the table gives another kind is refused,
/// and the child is still alive afterwards,
/// which is what says no signal was sent.
#[test]
fn an_ending_of_another_kind_is_refused_and_nothing_is_signalled() {
    let (blocker, mut child) = start_a_child("exec sleep 30");
    let (tasks_cgroup, namespace): (PathBuf, PathBuf) = child_paths(blocker.pid);
    let the: TheUnitsStop<'_> = the_units_stop(tasks_cgroup.as_path(), namespace.as_path());
    let answer: UnitNotStopped = UnitNotStopped::TheStopRefused {
        unit: String::from(UNIT),
        said: String::from("the manager answered a failure"),
    };
    let other_endings: [Ending; 5] = [
        Ending::EndBlockersThenUnmount,
        Ending::UnmountInPlaceByHandle,
        Ending::MakeTheParentASlaveThenMoveAndUnmount,
        Ending::EnterAndTakeTheCopyOut,
        Ending::Refuse(RefusalWord::HolderLocked),
    ];
    let reads: Cell<u32> = Cell::new(0);
    for ending in other_endings {
        let tasks: [Blocker; 1] = [blocker];
        let refused: TheFallbackThisCannotRun = end_the_units_tasks(TheFallbacksWork {
            the: &the,
            answer: &answer,
            ending,
            tasks: tasks.as_slice(),
            window: a_short_window(),
            wait: std::thread::sleep,
            caller_alive: || return true,
            read_the_state: |_stage: &SignalStage| {
                reads.set(reads.get() + 1);
                return TheUnitsStateAfterTheLastSignal::TheManagerHoldsNoUnit;
            },
        })
        .expect_err("the fallback serves one ending");
        assert!(
            refused.said.contains(UNIT),
            "the refusal names the unit: {}",
            refused.said
        );
        assert!(
            refused.said.contains("nothing was sent to any task"),
            "the refusal says nothing was sent: {}",
            refused.said
        );
    }
    assert_eq!(reads.get(), 0, "a refused fallback reads nothing");
    assert!(
        Blocker::read(blocker.pid).is_some(),
        "the child was never signalled"
    );
    let _killed: std::io::Result<()> = child.kill();
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(child, TWO_SECONDS);
}

/// A list of tasks past one act's bound is refused whole,
/// and nothing is read or signalled.
#[test]
fn a_task_list_past_one_acts_bound_is_refused_whole() {
    let (tasks_cgroup, namespace): (PathBuf, PathBuf) = child_paths(1);
    let the: TheUnitsStop<'_> = the_units_stop(tasks_cgroup.as_path(), namespace.as_path());
    let answer: UnitNotStopped = UnitNotStopped::TheUnitStayed {
        unit: String::from(UNIT),
        said: String::from("a task is still in the unit's control group when the wait ends"),
    };
    // What: one task more than one act's stage holds.
    // Why:  the stage answers an empty result for a longer list, which an act would report as tasks that went.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tooMany = Array.from({ length: MOST_BLOCKERS_ONE_ACT_HOLDS + 1 }, () => ({ pid: -1, started: 0 }));
    // ```
    let too_many: Vec<Blocker> = vec![
        Blocker {
            pid: -1,
            started: 0,
        };
        MOST_BLOCKERS_ONE_ACT_HOLDS + 1
    ];
    let reads: Cell<u32> = Cell::new(0);
    let refused: TheFallbackThisCannotRun = end_the_units_tasks(TheFallbacksWork {
        the: &the,
        answer: &answer,
        ending: THE_FALLBACKS_ENDING,
        tasks: too_many.as_slice(),
        window: a_short_window(),
        wait: std::thread::sleep,
        caller_alive: || return true,
        read_the_state: |_stage: &SignalStage| {
            reads.set(reads.get() + 1);
            return TheUnitsStateAfterTheLastSignal::TheManagerHoldsNoUnit;
        },
    })
    .expect_err("one act holds at most its own bound");
    assert_eq!(reads.get(), 0, "a refused fallback reads nothing");
    assert!(
        refused.said.contains("at most"),
        "the refusal names the bound: {}",
        refused.said
    );
}

/// The fallback serves the ending the table gives a locked holder that is this account's own unit,
/// and no other row's ending,
/// which is the gate this round changed.
#[test]
fn the_fallback_serves_the_locked_units_rows_ending_and_no_other() {
    let locked_unit: Ending = ending_of(HolderKind::LockedUnitHolder)
        .expect("the locked unit's row")
        .ending;
    assert_eq!(locked_unit, THE_FALLBACKS_ENDING);
    for row in THE_KINDS {
        if row.kind == HolderKind::LockedUnitHolder {
            continue;
        }
        assert_ne!(
            row.ending,
            THE_FALLBACKS_ENDING,
            "kind `{}` has the same ending as the locked unit's row",
            row.kind.word()
        );
    }
}

/// The signal stage's request entry point still refuses a task of a locked holder that is
/// this account's own unit,
/// so a request that names no stop cannot end one,
/// and the fallback above is the only way to that stage for this row.
#[test]
fn a_request_still_refuses_a_locked_units_holders_task() {
    let (blocker, mut child) = start_a_child("exec sleep 30");
    let holders: [AHolderProvedEndable; 1] = [AHolderProvedEndable {
        kind: HolderKind::LockedUnitHolder,
        pid: blocker.pid,
        started: blocker.started,
    }];
    let request: TheRequestThatEndsHolders<'_> = TheRequestThatEndsHolders {
        requester: Blocker {
            pid: blocker.pid,
            started: blocker.started,
        },
        holders: holders.as_slice(),
    };
    let refused = end_the_holders_the_request_names(&request, a_short_window(), std::thread::sleep)
        .expect_err("an ending that ends no blockers refuses the whole request");
    assert!(
        refused.said.contains(HolderKind::LockedUnitHolder.word()),
        "the refusal names the kind: {}",
        refused.said
    );
    assert!(
        refused.said.contains(THE_FALLBACKS_ENDING.word()),
        "the refusal names the ending the table gives it: {}",
        refused.said
    );
    assert!(
        Blocker::read(blocker.pid).is_some(),
        "the child was never signalled"
    );
    let _killed: std::io::Result<()> = child.kill();
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(child, TWO_SECONDS);
}

/// What:
///  Wait,
///  bounded,
///  until a tasks file the control wrote holds the numbers the control needs,
///  and answer what the read made of it.
/// Why:
///  A shell's child appears some milliseconds after the shell starts,
///  and a control that read once would pass or fail by how fast this host woke the thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tasks = waitForTasks(file, 1);
/// ```
fn wait_for_tasks(
    file: &Path,
    wanted: usize,
) -> Vec<Blocker> {
    let deadline: std::time::Instant = std::time::Instant::now() + Duration::from_secs(20);
    loop {
        let tasks: Vec<Blocker> =
            the_tasks_the_unit_holds(file).expect("the file is the control's own list");
        if tasks.len() >= wanted || std::time::Instant::now() >= deadline {
            return tasks;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The tasks of one unit are the numbers its control group's file lists,
/// each by the pair a pin is taken with,
/// and a group that is gone holds no task.
#[test]
fn the_tasks_the_unit_holds_are_the_numbers_the_kernel_lists() {
    // What: a folder of this control's own, which stands in for one control group's folder.
    // Why:  the read names a file, so a fixture folder holding one is the whole shape it needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = fixture('the_units_tasks_held');
    // ```
    let folder: PathBuf = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("the_units_tasks_held");
    let tasks_file: PathBuf = folder.join("cgroup.procs");
    let (blocker, mut child) = start_a_child("exec sleep 30");
    let listed: String = format!("{}\n", blocker.pid);
    std::fs::write(tasks_file.as_path(), listed.as_bytes()).expect("the file is written");
    let tasks: Vec<Blocker> = wait_for_tasks(tasks_file.as_path(), 1);
    assert_eq!(
        tasks,
        vec![blocker],
        "the number the file lists is the pair the pin is taken with"
    );
    // A control group the kernel removed holds no task, which is not a blind read.
    let gone_file: PathBuf = folder.join("gone").join("cgroup.procs");
    assert_eq!(
        the_tasks_the_unit_holds(gone_file.as_path()),
        Ok(Vec::new())
    );
    // A file another program wrote is no list, and the read refuses rather than ending nobody's task.
    let wrong_file: PathBuf = folder.join("wrong.procs");
    std::fs::write(wrong_file.as_path(), b"not-a-number\n").expect("the file is written");
    let refused: TheFallbackThisCannotRun =
        the_tasks_the_unit_holds(wrong_file.as_path()).expect_err("a file that is no list refuses");
    assert!(
        refused
            .said
            .contains(wrong_file.display().to_string().as_str()),
        "the refusal names the file: {}",
        refused.said
    );
    let _killed: std::io::Result<()> = child.kill();
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(child, TWO_SECONDS);
}

/// The tasks file of one unit sits below the unified hierarchy's root,
/// named by the control-group path a task's line printed.
#[test]
fn the_tasks_file_of_a_unit_is_below_the_control_groups_root() {
    let file: PathBuf = the_tasks_file_of(CGROUP);
    assert!(
        file.starts_with(
            crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::CONTROL_GROUP_ROOT
        ),
        "the file sits below the kernel's root: {}",
        file.display()
    );
    assert!(
        file.ends_with(crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::THE_TASKS_FILE),
        "the file is the kernel's own tasks file: {}",
        file.display()
    );
    assert!(
        !file.display().to_string().contains("//"),
        "a leading slash is not doubled: {}",
        file.display()
    );
}
