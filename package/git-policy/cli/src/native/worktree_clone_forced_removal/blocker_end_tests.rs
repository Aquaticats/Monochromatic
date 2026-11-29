//! Controls for the signal stage:
//!  a task that leaves on `SIGTERM` is never killed,
//!  a task that ignores it is killed after the window,
//!  a wrapper that ends during the wait sends no kill at all,
//!  a number no task has is gone,
//!  the endability read tells a task in an uninterruptible sleep from one it may end,
//!  the request serves a task of another account and a task of a unit by the one mechanism,
//!  and the pin names the process rather than its number,
//!  which a child test holds where the kernel has given a pinned child's ended number to another task.

use crate::process::member_signalled_through_its_pidfd::{
    Delivered,
    Pinned,
    PinnedMember,
};
use crate::process::process_tree::TreeMember;
use crate::test_support::spawn_owned;
use crate::worktree_clone_forced_removal::blocker_end::*;
use crate::worktree_clone_forced_removal::forced_arm_numbers::TimeoutWindow;
use crate::worktree_clone_forced_removal::holder_endings::HolderKind;
use crate::worktree_clone_forced_removal::holder_preflight::AHolderProvedEndable;
use std::process::Child;
use std::time::Duration;

/// A short window a control runs with,
/// because a control must not spend the shipped wait.
fn a_short_window() -> TimeoutWindow {
    return TimeoutWindow::at(Duration::from_millis(120), Duration::from_millis(10));
}

/// The bit of a process's ignored-signal mask that `SIGTERM` (15) occupies.
const TERM_IGNORED_BIT: u64 = 1 << (15 - 1);

/// Wait until a child has installed its own dispositions,
/// bounded,
/// because a shell that has not yet run its `trap` is a shell `SIGTERM` still reaches.
/// Why:
///  A stage that signals a child in the instant after `spawn` would test the kernel's default
///  disposition rather than the one the control built,
///  and the control's own reading of `/proc/<pid>/status` is what says the trap is in place.
fn wait_until_ready(
    pid: i32,
    ignores_term: bool,
) {
    for _attempt in 0..400 {
        let text: String =
            std::fs::read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
        let ready: bool = text
            .lines()
            .find(|line| return line.starts_with("SigIgn:"))
            .is_some_and(|line| {
                let mask: u64 =
                    u64::from_str_radix(line.trim_start_matches("SigIgn:").trim(), 16).unwrap_or(0);
                return (mask & TERM_IGNORED_BIT) != 0;
            });
        if ready {
            // The trap is in place, and the shell is waiting on its own child.
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!(
        "the child {pid} never installed the disposition this control needs (ignores TERM = {ignores_term})"
    );
}

/// Start one child that runs `body` under `sh -c` and answer its blocker and the child itself,
/// after the child has installed the dispositions the body sets.
///  The child leads a process group of its own,
/// which the test thread's fixtures kill when the thread ends,
///  so the `sleep` a body starts behind its shell goes with the test instead of outliving it (issue 6471).
fn start_child(body: &str) -> (Blocker, std::process::Child) {
    let mut command: std::process::Command = std::process::Command::new("sh");
    command.arg("-c").arg(body);
    // Quiet, because nothing reads this child's output: the sleep it starts gives the run's output pipe back by holding none.
    let child: std::process::Child =
        crate::test_support::spawn_owned_quiet(&mut command).expect("a child starts");
    let pid: i32 = i32::try_from(child.id()).expect("a child's number fits");
    let blocker: Blocker = Blocker::read(pid).expect("the new child has a record");
    if body.contains("trap") {
        wait_until_ready(pid, true);
    }
    return (blocker, child);
}

/// A task that leaves on `SIGTERM` is recorded as having left after the ask,
/// and no `SIGKILL` is sent.
#[test]
fn a_task_that_leaves_on_the_ask_is_not_killed() {
    let (blocker, mut child) = start_child("exec sleep 30");
    let stage: SignalStage =
        end_the_blockers(&[blocker], a_short_window(), std::thread::sleep, || {
            return true;
        });
    assert_eq!(stage.endings.len(), 1);
    assert_eq!(stage.endings[0].1, EndResult::ExitedAfterTheAsk);
    assert_eq!(stage.killed(), 0);
    assert!(!stage.caller_gone);
    let _reaped: std::io::Result<std::process::ExitStatus> = child.wait();
}

/// A task that ignores `SIGTERM` is killed after the window,
/// and the stage says so.
/// The trailing `:` keeps the shell from exec'ing the sleep,
/// which would put the ignored signal's handler out of the process the pin names.
#[test]
fn a_task_that_ignores_the_ask_is_killed() {
    let (blocker, mut child) = start_child("trap '' TERM; /bin/sleep 5; :");
    let stage: SignalStage =
        end_the_blockers(&[blocker], a_short_window(), std::thread::sleep, || {
            return true;
        });
    assert_eq!(stage.endings.len(), 1);
    assert_eq!(stage.endings[0].1, EndResult::Killed);
    assert_eq!(stage.killed(), 1);
    let _reaped: std::io::Result<std::process::ExitStatus> = child.wait();
}

/// A wrapper that ended during the wait sends no kill,
/// and the stage says the caller is gone.
#[test]
fn a_dead_wrapper_sends_no_kill() {
    let (blocker, mut child) = start_child("trap '' TERM; /bin/sleep 5; :");
    let stage: SignalStage =
        end_the_blockers(&[blocker], a_short_window(), std::thread::sleep, || {
            return false;
        });
    assert!(stage.caller_gone);
    assert_eq!(stage.killed(), 0);
    assert_eq!(stage.endings.len(), 1);
    assert_eq!(stage.unproven(), 1);
    // The child is still there, which is what "no kill was sent" means; the control ends it itself.
    let _killed = child.kill();
    let _reaped: std::io::Result<std::process::ExitStatus> = child.wait();
}

/// A number no task has is gone,
/// and nothing is sent to it.
#[test]
fn a_number_no_task_has_is_gone() {
    let blocker: Blocker = Blocker {
        pid: 2_000_000_000,
        started: 1,
    };
    let stage: SignalStage = end_the_blockers(
        &[blocker],
        a_short_window(),
        |_duration: std::time::Duration| {
            return;
        },
        || {
            return true;
        },
    );
    assert_eq!(stage.endings, vec![(blocker, EndResult::Gone)]);
    assert_eq!(stage.unproven(), 0);
}

/// A task in an uninterruptible sleep and a zombie are not endable,
/// and a live task is.
#[test]
fn the_endability_read_tells_the_states_apart() {
    assert!(!endable_from('D'));
    assert!(!endable_from('Z'));
    assert!(!endable_from('X'));
    assert!(endable_from('S'));
    assert!(endable_from('R'));
    let (_blocker, mut child) = start_child("exec sleep 30");
    let pid: i32 = i32::try_from(child.id()).expect("a number");
    // A child settling into its first exec passes through states this act refuses, so the control waits,
    // bounded, for the state the task will hold for its life.
    let mut settled: Endability = endability_of(std::path::Path::new("/proc"), pid);
    for _attempt in 0..400 {
        if matches!(settled, Endability::Endable(_)) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
        settled = endability_of(std::path::Path::new("/proc"), pid);
    }
    match settled {
        Endability::Endable(blocker) => assert!(blocker.started > 0),
        other => panic!("a live task is endable, not {other:?}"),
    }
    let _killed = child.kill();
    let _reaped: std::io::Result<std::process::ExitStatus> = child.wait();
    assert!(matches!(
        endability_of(std::path::Path::new("/proc"), 2_000_000_000),
        Endability::Gone
    ));
}

/// A list longer than one scan answers is refused whole,
/// so the stage never signals a list no report made and never leaves part of one unmentioned.
#[test]
fn a_list_past_the_bound_is_cut() {
    assert_eq!(MOST_BLOCKERS_ONE_ACT_HOLDS, 1024);
    let blocker: Blocker = Blocker {
        pid: 2_000_000_000,
        started: 1,
    };
    let many: Vec<Blocker> = vec![blocker; MOST_BLOCKERS_ONE_ACT_HOLDS + 5];
    let stage: SignalStage = end_the_blockers(
        &many,
        a_short_window(),
        |_duration: std::time::Duration| {
            return;
        },
        || {
            return true;
        },
    );
    // A list past the scan's bound is refused whole rather than cut to a prefix the report would not mention.
    assert!(stage.endings.is_empty());
    assert_eq!(ASK, 15);
    assert_eq!(KILL, 9);
}

//region the request that ends the holders two kinds share

/// The file whose number the kernel gives the next task of this PID namespace.
/// Why:
///  A number comes back only after the kernel has handed out every number below it,
///  so a control that needs one number twice has the namespace hand it out twice.
///  The kernel lets a task in a namespace whose owner it holds write this
///  (`CAP_CHECKPOINT_RESTORE`,
///  which a user namespace grants its own root).
const THE_LAST_NUMBER_FILE: &str = "/proc/sys/kernel/ns_last_pid";

/// How many times a control asks the namespace for the same number
/// when two tasks share one start time.
/// Why:
///  The kernel counts a start time in clock ticks,
///  so two tasks inside one tick share one,
///  and the control states the difference it needs rather than hoping the clock moved
///  (`AGENTS.md`'s rule about two file times applies to these two times too).
const TRIES_FOR_A_LATER_START_TIME: u32 = 8;

/// How long a try waits before it asks the namespace for the same number again.
const PAUSE_BEFORE_ANOTHER_TRY: Duration = Duration::from_millis(20);

/// The one that asks every request here:
/// this test process,
/// whose number and start time a request carries as its authority.
fn the_one_that_asks() -> Blocker {
    let number: i32 = i32::try_from(std::process::id()).expect("this process's number fits");
    return Blocker::read(number).expect("this process has a record");
}

/// One holder a request names,
/// with the kind the request says it is.
fn a_holder_of(
    kind: HolderKind,
    blocker: Blocker,
) -> AHolderProvedEndable {
    return AHolderProvedEndable {
        kind,
        pid: blocker.pid,
        started: blocker.started,
    };
}

/// What:
///  A request naming one holder of the kind another account's task has ends that task after the ask,
///  through the pin,
///  and records no kill.
/// Why:
///  This is the mechanism the two kinds share,
///  and the task is a child of this account standing in for another account's,
///  because a control may signal only a process it started.
///  What makes the real kind's ending the same call is the handler's privilege:
///  `pidfd_send_signal(2)` refuses `EPERM` where the caller may not signal that task,
///  so the mechanism reads no account.
#[test]
fn a_request_ends_a_task_of_another_account() {
    let (holder, mut child) = start_child("exec sleep 30");
    let holders: [AHolderProvedEndable; 1] = [a_holder_of(HolderKind::OtherAccountTask, holder)];
    let request: TheRequestThatEndsHolders<'_> = TheRequestThatEndsHolders {
        requester: the_one_that_asks(),
        holders: &holders,
    };
    let stage: SignalStage =
        end_the_holders_the_request_names(&request, a_short_window(), std::thread::sleep)
            .expect("the request names one holder of a kind the stage ends");
    assert_eq!(stage.endings, vec![(holder, EndResult::ExitedAfterTheAsk)]);
    assert_eq!(stage.killed(), 0);
    assert!(!stage.caller_gone);
    let _reaped: std::io::Result<std::process::ExitStatus> = child.wait();
}

/// What:
///  A request naming one holder of a unit's kind,
///  whose task ignores the ask,
///  ends it with the `SIGKILL` the wait ends at,
///  and asks no manager for anything.
/// Why:
///  The owner's answer of 2026-11-28 ends a task of a system unit by the same mechanism,
///  which is the one another account's task takes,
///  so the one difference this control shows is the wait's other end,
///  and nothing here reads a control group or a unit.
#[test]
fn a_request_kills_a_task_of_a_unit_that_ignores_the_ask() {
    let (holder, mut child) = start_child("trap '' TERM; /bin/sleep 5; :");
    let holders: [AHolderProvedEndable; 1] = [a_holder_of(HolderKind::UnitTask, holder)];
    let request: TheRequestThatEndsHolders<'_> = TheRequestThatEndsHolders {
        requester: the_one_that_asks(),
        holders: &holders,
    };
    let stage: SignalStage =
        end_the_holders_the_request_names(&request, a_short_window(), std::thread::sleep)
            .expect("the request names one holder of a kind the stage ends");
    assert_eq!(stage.endings, vec![(holder, EndResult::Killed)]);
    assert_eq!(stage.killed(), 1);
    let _reaped: std::io::Result<std::process::ExitStatus> = child.wait();
}

/// What:
///  A request naming a kind the table ends some other way is refused whole,
///  and nothing is sent to any holder it names.
/// Why:
///  A locked holder's task is what the round for a locked namespace ends,
///  and a taskless namespace has no task to signal,
///  so a stage that signalled one would end a holder the table does not give it.
#[test]
fn a_request_of_a_kind_the_stage_does_not_end_is_refused_whole() {
    let (holder, mut child) = start_child("exec sleep 30");
    let holders: [AHolderProvedEndable; 1] = [a_holder_of(HolderKind::LockedHolder, holder)];
    let request: TheRequestThatEndsHolders<'_> = TheRequestThatEndsHolders {
        requester: the_one_that_asks(),
        holders: &holders,
    };
    let refused: TheRequestThisCannotServe =
        end_the_holders_the_request_names(&request, a_short_window(), std::thread::sleep)
            .expect_err("a locked holder's ending is not this stage's");
    assert!(refused.said.contains("locked-holder"), "{}", refused.said);
    assert!(
        refused
            .said
            .contains("stop-the-accounts-own-unit-and-go-on"),
        "{}",
        refused.said
    );
    assert!(
        child.try_wait().expect("the holder answers").is_none(),
        "nothing signalled the holder"
    );
    let _killed: std::io::Result<()> = child.kill();
    let _reaped: std::io::Result<std::process::ExitStatus> = child.wait();
}

/// What:
///  A request whose own process has gone ends nothing,
///  and names every holder it left.
/// Why:
///  The decision of 2026-11-22 keeps a forced request's authority only while the command that asked lives,
///  and a number no task has is a proof of absence rather than an unproven read.
#[test]
fn a_request_whose_process_has_gone_sends_nothing() {
    let (requester, mut requester_child) = start_child("exec sleep 30");
    let _killed: std::io::Result<()> = requester_child.kill();
    let _reaped: std::io::Result<std::process::ExitStatus> = requester_child.wait();
    let (holder, mut child) = start_child("exec sleep 30");
    let holders: [AHolderProvedEndable; 1] = [a_holder_of(HolderKind::OtherAccountTask, holder)];
    let request: TheRequestThatEndsHolders<'_> = TheRequestThatEndsHolders {
        requester,
        holders: &holders,
    };
    let stage: SignalStage =
        end_the_holders_the_request_names(&request, a_short_window(), std::thread::sleep)
            .expect("a request whose process has gone is served with nothing");
    assert!(stage.caller_gone);
    assert_eq!(stage.endings, vec![(holder, EndResult::Unproven)]);
    assert_eq!(stage.killed(), 0);
    assert!(
        child.try_wait().expect("the holder answers").is_none(),
        "nothing signalled the holder"
    );
    let _killed_holder: std::io::Result<()> = child.kill();
    let _reaped_holder: std::io::Result<std::process::ExitStatus> = child.wait();
}

/// What:
///  A holder whose task went before the stage pinned it is gone,
///  and no signal is sent to whatever the kernel gave its number next.
/// Why:
///  A task that ends between the read and the signal is its own answer,
///  and it is not one the stage may read as an end it made.
#[test]
fn a_request_names_a_task_that_has_gone_and_answers_gone() {
    let (holder, mut child) = start_child("exec sleep 30");
    let _killed: std::io::Result<()> = child.kill();
    let _reaped: std::io::Result<std::process::ExitStatus> = child.wait();
    let holders: [AHolderProvedEndable; 1] = [a_holder_of(HolderKind::OtherAccountTask, holder)];
    let request: TheRequestThatEndsHolders<'_> = TheRequestThatEndsHolders {
        requester: the_one_that_asks(),
        holders: &holders,
    };
    let stage: SignalStage =
        end_the_holders_the_request_names(&request, a_short_window(), std::thread::sleep)
            .expect("the request is served");
    assert_eq!(stage.endings, vec![(holder, EndResult::Gone)]);
    assert_eq!(stage.killed(), 0);
}

/// What:
///  A holder that is still there when the stage's own wait ends is recorded as having survived,
///  with the kill sent.
/// Why:
///  The stage reads the pin after the kill,
///  and the kernel's notification reaches a pidfd whichever way the task ended,
///  so the answer "still there" is stated here rather than waited out:
///  a task a control can start is zombie by the time the kill returns
///  (`member_signalled_through_its_pidfd.rs`,
///  and no run of this crate may hold a task in uninterruptible sleep).
#[test]
fn a_task_that_is_still_there_at_the_wait_s_end_is_survived() {
    let (holder, mut child) = start_child("trap '' TERM; /bin/sleep 5; :");
    let holders: [AHolderProvedEndable; 1] = [a_holder_of(HolderKind::UnitTask, holder)];
    let request: TheRequestThatEndsHolders<'_> = TheRequestThatEndsHolders {
        requester: the_one_that_asks(),
        holders: &holders,
    };
    crate::process::member_signalled_through_its_pidfd::state_the_task_has_not_ended();
    let served = end_the_holders_the_request_names(&request, a_short_window(), std::thread::sleep);
    crate::process::member_signalled_through_its_pidfd::let_the_task_end_be_noticed();
    let stage: SignalStage = served.expect("the request is served");
    assert_eq!(stage.endings, vec![(holder, EndResult::Survived)]);
    let _reaped: std::io::Result<std::process::ExitStatus> = child.wait();
}

/// What:
///  A request naming more holders than one scan answers is refused whole,
///  with the sentence naming the bound.
/// Why:
///  A list that long was never one scan's answer,
///  so the stage refuses it rather than serving a prefix of it.
#[test]
fn a_request_past_the_scans_bound_is_refused_whole() {
    let blocker: Blocker = Blocker {
        pid: 2_000_000_000,
        started: 1,
    };
    let many: Vec<AHolderProvedEndable> =
        vec![a_holder_of(HolderKind::UnitTask, blocker); MOST_BLOCKERS_ONE_ACT_HOLDS + 5];
    let request: TheRequestThatEndsHolders<'_> = TheRequestThatEndsHolders {
        requester: the_one_that_asks(),
        holders: many.as_slice(),
    };
    let refused: TheRequestThisCannotServe =
        end_the_holders_the_request_names(&request, a_short_window(), std::thread::sleep)
            .expect_err("a request past the bound is refused");
    assert!(
        refused.said.contains("at most 1024"),
        "the sentence names the bound: {}",
        refused.said
    );
}

/// What:
///  The pin names the process and not its number:
///  a pinned child has ended and been reaped,
///  the kernel has given its number to another task,
///  the signal through the pin answers `ESRCH` and reaches nothing,
///  and the number with the ended child's start time is a pair the pin refuses.
/// Why:
///  This is the rule the round's own mechanism rests on:
///  `pidfd_send_signal(2)` sends the signal through "a stable reference to a specific process",
///  and it fails with `ESRCH` where "the target process" is one that "does not exist",
///  because it "has terminated and been waited on".
///  `kill(2)` names a number instead,
///  and a number is one "that may have been recycled for another process".
///  A number comes back only after the kernel hands out every number below it,
///  so the body runs in a PID namespace of its own,
///  and it writes `/proc/sys/kernel/ns_last_pid` to make the namespace hand out the same number twice.
///  `pidfd_send_signal(2)` requires the caller to be in the target's PID namespace
///  or an ancestor of it,
///  which the body is.
///
/// Limits:
///  The namespace is the kernel's,
///  not another account's.
///  What makes the real kind's signal need the handler is privilege,
///  not the number,
///  and the pin's own rule is the same either way.
#[test]
fn the_pin_names_the_process_and_not_its_number() {
    let output: std::process::Output = crate::child_test_process::passed(
        crate::child_test_process::ChildTest {
            exact_test: "worktree_clone_forced_removal::blocker_end::tests::a_pinned_childs_number_is_taken",
            ignored: true,
            running_program: Some(crate::child_test_process::ProgramRunningTheTest {
                program: "unshare",
                arguments_before_the_test_binary: &[
                    "--user",
                    "--map-root-user",
                    "--pid",
                    "--fork",
                    "--mount-proc",
                ],
            }),
            ..crate::child_test_process::ChildTest::default()
        },
    );
    let said: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    for line in [
        "the pinned child has ended",
        "the taker has the pinned number",
        "the pin's signal=esrch",
        "the taker=alive",
        "the recorded pair=gone",
    ] {
        assert!(
            said.contains(line),
            "the child's own line says {line}: {said}"
        );
    }
}

/// What:
///  The number the kernel gives the next task of this namespace,
///  made the number asked for by writing the one below it.
/// Why:
///  The kernel hands out numbers in order,
///  so the only way to make one come back is to take the namespace's own counter back to it.
fn the_next_number() -> i32 {
    let text: String = std::fs::read_to_string(THE_LAST_NUMBER_FILE)
        .unwrap_or_else(|error| panic!("the namespace's last number is read: {error}"));
    let last: i32 = text
        .trim()
        .parse()
        .unwrap_or_else(|error| panic!("the namespace's last number is a number: {error}"));
    say_the_last_number(last);
    return last.saturating_add(1);
}

/// Write the namespace's last number,
/// so the next task gets the one above it.
fn say_the_last_number(last: i32) {
    std::fs::write(THE_LAST_NUMBER_FILE, last.to_string())
        .unwrap_or_else(|error| panic!("the namespace's last number is written: {error}"));
}

/// Start one task that waits until it is ended.
fn a_task_that_waits() -> Child {
    let mut command: std::process::Command = std::process::Command::new("sh");
    command.arg("-c").arg("exec sleep 30");
    return spawn_owned(&mut command).expect("a child starts");
}

/// What:
///  The inner half of `the_pin_names_the_process_and_not_its_number`:
///  pin a child,
///  end and reap it,
///  have the kernel give its number to a task that waits,
///  and signal through the pin.
/// Why:
///  It runs only in the PID namespace its parent starts it in,
///  because the number has to come back,
///  and only there may this process write the namespace's own counter.
#[test]
#[ignore = "the inner half of `the_pin_names_the_process_and_not_its_number`, in a PID namespace of its own"]
fn a_pinned_childs_number_is_taken() {
    let pinned_number: i32 = the_next_number();
    let mut pinned_child: Child = a_task_that_waits();
    let started: i32 = i32::try_from(pinned_child.id()).expect("a child's number fits");
    assert_eq!(
        started, pinned_number,
        "the namespace hands out the number this control asked for"
    );
    let held: Blocker = Blocker::read(pinned_number).expect("the pinned child's record is read");
    let pin: PinnedMember = match PinnedMember::open(&TreeMember {
        pid: held.pid,
        started: held.started,
    }) {
        Pinned::Held(pin) => pin,
        _other => panic!("the kernel makes a descriptor for a live child"),
    };
    let _killed: std::io::Result<()> = pinned_child.kill();
    let _reaped: std::io::Result<std::process::ExitStatus> = pinned_child.wait();
    println!("the pinned child has ended: number={pinned_number}");
    let mut taker: Option<Child> = None;
    let mut taker_record: Option<Blocker> = None;
    for _attempt in 0..TRIES_FOR_A_LATER_START_TIME {
        if let Some(mut stale) = taker.take() {
            let _killed_stale: std::io::Result<()> = stale.kill();
            let _reaped_stale: std::io::Result<std::process::ExitStatus> = stale.wait();
        }
        say_the_last_number(pinned_number - 1);
        let candidate: Child = a_task_that_waits();
        let taken: i32 = i32::try_from(candidate.id()).expect("a child's number fits");
        assert_eq!(
            taken, pinned_number,
            "the kernel gives the pinned child's number to another task"
        );
        let record: Blocker = Blocker::read(pinned_number).expect("the taker's record is read");
        if record.started == held.started {
            // What: the two tasks started inside one clock tick, so this number's pair would still name the pinned child.
            // Why:  the control states the difference it needs, and asks the namespace for the number again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (record.started === held.started) { taker = candidate; pause(); continue; }
            // ```
            taker = Some(candidate);
            std::thread::sleep(PAUSE_BEFORE_ANOTHER_TRY);
            continue;
        }
        taker_record = Some(record);
        taker = Some(candidate);
        break;
    }
    let taken: Blocker =
        taker_record.expect("the taker started in a later clock tick than the pinned child");
    let mut running: Child = taker.expect("the taker is running");
    println!(
        "the taker has the pinned number: number={} started={}",
        taken.pid, taken.started
    );
    let sent: Delivered = pin.signal(KILL);
    assert_eq!(
        sent,
        Delivered::Gone,
        "the signal through the pin answers `ESRCH` once the task it names has been waited on"
    );
    println!("the pin's signal=esrch");
    assert!(
        running.try_wait().expect("the taker answers").is_none(),
        "the signal through the pin ended the task that took the number"
    );
    println!("the taker=alive");
    match PinnedMember::open(&TreeMember {
        pid: held.pid,
        started: held.started,
    }) {
        Pinned::Gone => println!("the recorded pair=gone"),
        _other => panic!(
            "a pair whose start time no task has must not be pinned, and this one names the taker otherwise"
        ),
    }
    assert!(
        pin.has_ended(),
        "the descriptor says the task it names ended"
    );
    let _killed_taker: std::io::Result<()> = running.kill();
    let _reaped_taker: std::io::Result<std::process::ExitStatus> = running.wait();
}

//endregion
