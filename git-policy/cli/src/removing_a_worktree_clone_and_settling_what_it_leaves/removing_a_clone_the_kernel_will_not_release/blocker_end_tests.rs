//! Controls for the signal stage:
//!  a task that leaves on `SIGTERM` is never killed,
//!  a task that ignores it is killed after the window,
//!  a wrapper that ends during the wait sends no kill at all,
//!  a number no task has is gone,
//!  the endability read tells a task in an uninterruptible sleep from one it may end,
//!  the request serves a task of another account and a task of a unit by the one mechanism,
//!  it serves the tasks of a mount namespace the kernel locked the same way,
//!  which a child of this account holds in a user namespace of its own,
//!  and the pin names the process rather than its number,
//!  which a child test holds in a PID namespace of its own,
//!  where another task is created holding a pinned child's ended number.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this_control_ran_elsewhere;
/// The name of the control this file asks about,
/// by its place in the four the statement covers.
const THE_SIGNAL_CONTROL: &str =
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::THE_FOUR_PID_NAMESPACE_CONTROLS[0];
/// The name of the control this file asks about,
/// by its place in the four the statement covers.
const THE_PIN_CONTROL: &str =
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::THE_FOUR_PID_NAMESPACE_CONTROLS[1];

use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::{
    Delivered,
    Pinned,
    PinnedMember,
};
use monochromatic_starting_and_watching_programs::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::TreeMember;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::a_task_of_a_number_the_control_asks_for::{
    ATaskOfANumber,
    PAUSE_BEFORE_ANOTHER_TRY,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::mounting_the_proc_of_this_pid_namespace::mount_the_proc_of_this_pid_namespace;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_locked_holders_own_unit::{
    AHolderCgroupLineStatedByAControl,
    a_holder_cgroup_line_a_control_states,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::*;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::TimeoutWindow;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::HolderKind;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_preflight::AHolderProvedEndable;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::namespace_owner::{
    NamespaceOwner,
    read_the_owner,
};
use std::process::Child;
use std::time::Duration;

/// A short window a control runs with,
/// because a control must not spend the shipped wait.
fn a_short_window() -> TimeoutWindow {
    return TimeoutWindow::at(Duration::from_millis(120), Duration::from_millis(10));
}

/// The bit of a process's ignored-signal mask that `SIGTERM` (15) occupies.
const TERM_IGNORED_BIT: u64 = 1 << (15 - 1);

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
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::spawn_owned_quiet(&mut command)
            .expect("a child starts");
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
    let (blocker, child) = start_child("exec sleep 30");
    let stage: SignalStage =
        end_the_blockers(&[blocker], a_short_window(), std::thread::sleep, || {
            return true;
        });
    assert_eq!(stage.endings.len(), 1);
    assert_eq!(stage.endings[0].1, EndResult::ExitedAfterTheAsk);
    assert_eq!(stage.killed(), 0);
    assert!(!stage.caller_gone);
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(child, TWO_SECONDS);
}

/// A task that ignores `SIGTERM` is killed after the window,
/// and the stage says so.
/// The trailing `:` keeps the shell from exec'ing the sleep,
/// which would put the ignored signal's handler out of the process the pin names.
#[test]
fn a_task_that_ignores_the_ask_is_killed() {
    let (blocker, child) = start_child("trap '' TERM; /bin/sleep 5; :");
    let stage: SignalStage =
        end_the_blockers(&[blocker], a_short_window(), std::thread::sleep, || {
            return true;
        });
    assert_eq!(stage.endings.len(), 1);
    assert_eq!(stage.endings[0].1, EndResult::Killed);
    assert_eq!(stage.killed(), 1);
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(child, TWO_SECONDS);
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
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(child, TWO_SECONDS);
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
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(child, TWO_SECONDS);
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

/// How many times a control asks the namespace for the same number
/// when two tasks share one start time.
/// Why:
///  The kernel counts a start time in clock ticks,
///  so two tasks inside one tick share one,
///  and the control states the difference it needs rather than hoping the clock moved
///  (`AGENTS.md`'s rule about two file times applies to these two times too).
const TRIES_FOR_A_LATER_START_TIME: u32 = 8;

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
    let (holder, child) = start_child("exec sleep 30");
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
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(child, TWO_SECONDS);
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
    let (holder, child) = start_child("trap '' TERM; /bin/sleep 5; :");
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
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(child, TWO_SECONDS);
}

/// What:
///  A request naming a kind the table ends some other way is refused whole,
///  and nothing is sent to any holder it names.
/// Why:
///  A locked namespace whose tasks are a service unit of this account's own manager takes that manager's stop,
///  and a taskless namespace has no task to signal,
///  so a stage that signalled one would end a holder the table does not give it.
#[test]
fn a_request_of_a_kind_the_stage_does_not_end_is_refused_whole() {
    let (holder, mut child) = start_child("exec sleep 30");
    let holders: [AHolderProvedEndable; 1] = [a_holder_of(HolderKind::LockedUnitHolder, holder)];
    let request: TheRequestThatEndsHolders<'_> = TheRequestThatEndsHolders {
        requester: the_one_that_asks(),
        holders: &holders,
    };
    let refused: TheRequestThisCannotServe =
        end_the_holders_the_request_names(&request, a_short_window(), std::thread::sleep)
            .expect_err("a locked unit's stop is not this stage's");
    assert!(
        refused.said.contains("locked-unit-holder"),
        "{}",
        refused.said
    );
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
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(child, TWO_SECONDS);
}

/// What:
///  The program the holder of a locked namespace runs once it is started,
///  which holds still until the control or the stage ends it.
/// Why:
///  The holder must be a task with no work of its own,
///  so the only thing that ends it is the signal this control sends,
///  and it holds no stream of this run because it is started on the null device.
const PROGRAM_A_LOCKED_HOLDERS_TASK_RUNS: &str = "/bin/sleep";

/// How long that program waits before it would end by itself.
/// Why:
///  A holder the control fails to end must not outlive the test,
///  so its hold is longer than anything the control does and shorter than a gate's own deadline.
const THE_HOLD_A_LOCKED_HOLDERS_TASK_KEEPS: &str = "30";

/// How many tries a control waits for the kernel to answer a namespace's owner.
/// Why:
///  `unshare` makes the two namespaces between the start and the `exec`,
///  so a read made at once may find the parent's namespace,
///  and the control states the wait rather than sleeping for a guess.
const TRIES_FOR_THE_HOLDERS_OWN_NAMESPACE: u32 = 400;

/// How long each of those tries waits.
const PAUSE_BEFORE_READING_THE_OWNER_AGAIN: Duration = Duration::from_millis(5);

/// What:
///  Start one child in a user namespace and a mount namespace of its own,
///  which `unshare` makes before it hands the process to the program,
///  and answer the blocker that names it and the child itself.
/// Why:
///  A mount namespace made together with a new user namespace is owned by it,
///  and the kernel locks every mount such a namespace receives
///  (`mount_namespaces(7)`,
///  "Restrictions on mount namespaces",
///  point [1] and point [3],
///  whose worked example shows `unshare --user --map-root-user --mount` answering `EINVAL` to `umount2`),
///  so this is the shape a sandbox or a rootless container has,
///  and it is what the two controls below are about.
///  The child is this account's own and is started through `spawn_owned_quiet`,
///  so its group dies with the test thread and it holds none of this run's output.
fn start_a_child_in_a_user_namespace_of_its_own() -> (Blocker, Child) {
    // What: the command that gives the child the two namespaces: one user namespace it is root of, and one mount
    //  namespace owned by that user namespace.
    // Why:  `unshare` makes both between its own start and the `exec`, and it never asks for a procfs, because a
    //  control of this round mounts nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command('unshare');
    // command.args = ['--user', '--map-root-user', '--mount', '--propagation', 'private', '--', '/bin/sleep', '30'];
    // ```
    let mut command: std::process::Command = std::process::Command::new("unshare");
    command
        .arg("--user")
        .arg("--map-root-user")
        .arg("--mount")
        .arg("--propagation")
        .arg("private")
        .arg("--")
        .arg(PROGRAM_A_LOCKED_HOLDERS_TASK_RUNS)
        .arg(THE_HOLD_A_LOCKED_HOLDERS_TASK_KEEPS);
    let child: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::spawn_owned_quiet(&mut command)
        .expect("a child starts");
    let pid: i32 = i32::try_from(child.id()).expect("a child's number fits");
    // What: the number and the start time of the task that holds the numbers, read from the one record that has both.
    // Why: the stage names a task by the pair, and a number alone is one another process can take.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const blocker = Blocker.read(pid);
    // ```
    let blocker: Blocker = Blocker::read(pid).expect("the new child has a record");
    return (blocker, child);
}

/// What:
///  Wait,
///  bounded,
///  until the holder's mount namespace is owned by a user namespace other than this process's own,
///  and answer what the read said.
/// Why:
///  That is the one fact the preflight reads to call a holder locked
///  (`namespace_owner.rs`,
///  `NamespaceOwner::locked`),
///  and a read made before `unshare` ran would name this process's own namespace.
///  A holder that never gets there fails the control with the answer it last read,
///  which is what a host or a container that refuses the two namespaces gives.
fn wait_for_the_holders_own_user_namespace(pid: i32) -> NamespaceOwner {
    let path: String = format!("/proc/{pid}/ns/mnt");
    for _attempt in 0..TRIES_FOR_THE_HOLDERS_OWN_NAMESPACE {
        if let Ok(owner) = read_the_owner(std::path::Path::new(path.as_str()))
            && owner.locked()
        {
            return owner;
        }
        std::thread::sleep(PAUSE_BEFORE_READING_THE_OWNER_AGAIN);
    }
    panic!(
        "the holder {pid} never held a mount namespace owned by a user namespace of its own: unshare answered {} for its own start",
        read_the_owner(std::path::Path::new(path.as_str()))
            .err()
            .map(|refused| return refused.to_string())
            .unwrap_or_else(|| return String::from("a namespace this process owns"))
    );
}

/// What:
///  A request naming the task of a locked namespace ends it after the ask,
///  through the pin,
///  and records no kill.
/// Why:
///  This is the ending the two-forces design's third decision gives a locked
///  namespace that is no service unit of the account's own user manager:
///  no unmount reaches the copy the kernel locked,
///  so its tasks are what frees it.
///  The holder is a child of this account in a user namespace and a mount namespace of its own,
///  which the kernel locked.
///  That is the shape a sandbox has.
///  It is a stand-in for one,
///  because no control may signal a process it did not start.
///  What this control does not show is the copy going with the namespace.
///  That needs a real pool,
///  and it is the guest arm's `locked-holder-refused` phase's to show.
#[test]
fn a_request_ends_a_locked_namespaces_tasks() {
    let (holder, child) = start_a_child_in_a_user_namespace_of_its_own();
    let owner: NamespaceOwner = wait_for_the_holders_own_user_namespace(holder.pid);
    assert!(
        owner.locked(),
        "the holder's mount namespace is owned by a user namespace of its own"
    );
    // What: the read the kind is named by: the holder's unified control-group line and this account's own number.
    // Why: a locked holder is this kind only when no service unit of this account's own user manager holds it, which is
    //  what the answer's `Err` says, and the other kind's row is the manager's stop. The line is stated because the
    //  machine may hold this test itself in a service unit of that manager, and the control's holder is read by its kind
    //  rather than by the unit the host runs the test in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = `0::/user.slice/user-${ours}.slice/user@${ours}.service/session-control.scope`;
    // const stated = aHolderCgroupLineAControlStates(line);
    // assert(theUnitOfTheAccountsManager(line, ours) instanceof Error);
    // ```
    let ours: u32 = unsafe { libc::getuid() };
    let line: String =
        format!("0::/user.slice/user-{ours}.slice/user@{ours}.service/session-control.scope");
    let _stated: AHolderCgroupLineStatedByAControl =
        a_holder_cgroup_line_a_control_states(line.as_str());
    assert!(
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_locked_holders_own_unit::the_unit_of_the_accounts_manager(
            line.as_str(),
            ours
        )
        .is_err(),
        "no service unit of this account's own user manager holds the holder: {line}"
    );
    let holders: [AHolderProvedEndable; 1] = [a_holder_of(HolderKind::LockedHolder, holder)];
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
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(child, TWO_SECONDS);
}

/// What:
///  The same request over a locked namespace's task that ignores the ask ends it with the `SIGKILL` the wait ends at.
/// Why:
///  A sandbox's task gets no more of a disposition than a unit's does,
///  and the stage's own two ends are what a person reads afterwards,
///  so the other end is held here as the two kinds' own controls hold it.
///  The holder ignores `SIGTERM` by its own disposition,
///  which a task in a user namespace may set for itself.
#[test]
fn a_request_kills_a_locked_namespaces_task_that_ignores_the_ask() {
    // What: the same two namespaces, with a shell inside them that ignores the ask and waits.
    // Why:  `trap` sets the disposition before the wait, and `exec` would replace the shell's own disposition, so the
    //  shell runs the sleep as its child and holds the pin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command('unshare');
    // command.args = ['--user', '--map-root-user', '--mount', '--propagation', 'private', '--', 'sh', '-c', "trap '' TERM; /bin/sleep 30"];
    // ```
    let mut command: std::process::Command = std::process::Command::new("unshare");
    command
        .arg("--user")
        .arg("--map-root-user")
        .arg("--mount")
        .arg("--propagation")
        .arg("private")
        .arg("--")
        .arg("sh")
        .arg("-c")
        .arg("trap '' TERM; /bin/sleep 30; :");
    let child: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::spawn_owned_quiet(&mut command)
        .expect("a child starts");
    let pid: i32 = i32::try_from(child.id()).expect("a child's number fits");
    wait_for_the_holders_own_user_namespace(pid);
    let holder: Blocker = Blocker::read(pid).expect("the holder's record is read");
    wait_until_ready(pid, true);
    let holders: [AHolderProvedEndable; 1] = [a_holder_of(HolderKind::LockedHolder, holder)];
    let request: TheRequestThatEndsHolders<'_> = TheRequestThatEndsHolders {
        requester: the_one_that_asks(),
        holders: &holders,
    };
    let stage: SignalStage =
        end_the_holders_the_request_names(&request, a_short_window(), std::thread::sleep)
            .expect("the request names one holder of a kind the stage ends");
    assert_eq!(stage.endings, vec![(holder, EndResult::Killed)]);
    assert_eq!(stage.killed(), 1);
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(child, TWO_SECONDS);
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
    let _reaped: std::io::Result<std::process::ExitStatus> =
        wait_within(requester_child, TWO_SECONDS);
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
    let _reaped_holder: std::io::Result<std::process::ExitStatus> = wait_within(child, TWO_SECONDS);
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
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(child, TWO_SECONDS);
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
    let (holder, child) = start_child("trap '' TERM; /bin/sleep 5; :");
    let holders: [AHolderProvedEndable; 1] = [a_holder_of(HolderKind::UnitTask, holder)];
    let request: TheRequestThatEndsHolders<'_> = TheRequestThatEndsHolders {
        requester: the_one_that_asks(),
        holders: &holders,
    };
    monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::state_the_task_has_not_ended();
    let served = end_the_holders_the_request_names(&request, a_short_window(), std::thread::sleep);
    monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::let_the_task_end_be_noticed();
    let stage: SignalStage = served.expect("the request is served");
    assert_eq!(stage.endings, vec![(holder, EndResult::Survived)]);
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(child, TWO_SECONDS);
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
///  The body runs in a PID namespace of its own,
///  where a task that has ended and been waited for can have its number taken again,
///  and it asks the kernel for that number with `clone3(2)`'s `set_tid`
///  rather than writing the namespace's own counter,
///  because the gate's container shows no writable `/proc/sys` and refuses a full procfs mount there
///  (`doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md`).
///  The records it reads are that namespace's own,
///  through the procfs view `subset=pid`,
///  which the kernel lets a user namespace mount where a full instance is refused.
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
///  The number is asked for at a task's own creation,
///  which is the same hazard a counter's reuse is:
///  a number that named a task which has ended and been waited on names another task.
#[test]
fn the_pin_names_the_process_and_not_its_number() {
    // What: the run's own statement that this control ran outside the container which reads it, which is the gate's suite
    //       image.
    // Why: that image's engine lays files over parts of the container's `/proc`, so the kernel refuses the procfs below
    //      there; the gate runs this control on the machine itself and states the place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (theRunStatesThisControlRanElsewhere(THE_PIN_CONTROL)) return;
    // ```
    if the_run_states_this_control_ran_elsewhere(THE_PIN_CONTROL) {
        return;
    }
    let output: std::process::Output = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::passed(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test: "removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::tests::a_pinned_childs_number_is_taken",
            ignored: true,
            running_program: Some(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ProgramRunningTheTest {
                program: "unshare",
                arguments_before_the_test_binary: &[
                    "--user",
                    "--map-root-user",
                    "--pid",
                    "--fork",
                    "--mount",
                    "--propagation",
                    "private",
                ],
            }),
            ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        },
    );
    let said: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    for line in [
        "the proc of this pid namespace=mounted with subset=pid",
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

/// Start one task that waits until it is ended.
fn a_task_that_waits() -> Child {
    let mut command: std::process::Command = std::process::Command::new("sh");
    command.arg("-c").arg("exec sleep 30");
    return spawn_owned(&mut command).expect("a child starts");
}

/// What:
///  The inner half of `the_pin_names_the_process_and_not_its_number`:
///  mount the procfs of this PID namespace,
///  pin a child,
///  end and reap it,
///  start another task holding its number,
///  and signal through the pin.
/// Why:
///  It runs only in the PID namespace its parent starts it in,
///  because the number has to come to another task,
///  and only a namespace this run's own user namespace owns lets this process choose a task's number.
#[test]
#[ignore = "the inner half of `the_pin_names_the_process_and_not_its_number`, in a PID namespace of its own"]
fn a_pinned_childs_number_is_taken() {
    mount_the_proc_of_this_pid_namespace();
    println!("the proc of this pid namespace=mounted with subset=pid");
    let mut pinned_child: Child = a_task_that_waits();
    let pinned_number: i32 = i32::try_from(pinned_child.id()).expect("a child's number fits");
    let held: Blocker = Blocker::read(pinned_number).expect("the pinned child's record is read");
    let pin: PinnedMember = match PinnedMember::open(&TreeMember {
        pid: held.pid,
        started: held.started,
    }) {
        Pinned::Held(pin) => pin,
        _other => panic!("the kernel makes a descriptor for a live child"),
    };
    let _killed: std::io::Result<()> = pinned_child.kill();
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(pinned_child, TWO_SECONDS);
    println!("the pinned child has ended: number={pinned_number}");
    let mut taker: Option<ATaskOfANumber> = None;
    let mut taker_record: Option<Blocker> = None;
    for _attempt in 0..TRIES_FOR_A_LATER_START_TIME {
        if let Some(stale) = taker.take() {
            stale.end();
        }
        let candidate: ATaskOfANumber = ATaskOfANumber::start(pinned_number);
        let record: Blocker = Blocker::read(pinned_number).expect("the taker's record is read");
        if record.started == held.started {
            // What: the two tasks started inside one clock tick, so this number's pair would still name the pinned child.
            // Why:  the control states the difference it needs, and has the number given to another task again.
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
    let running: ATaskOfANumber = taker.expect("the taker is running");
    assert!(
        !running.has_ended(),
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
    running.end();
}

/// What:
///  The stage's `SIGKILL` reaches the process it pinned and never a task that took that number:
///  the task the stage was handed ends between its ask and its kill,
///  the kernel gives its number to another task,
///  and the stage ends nothing while that other task keeps running.
/// Why:
///  This is the hazard the pin exists to prevent,
///  and the one no control of this file planted:
///  each of them either drove `PinnedMember::signal` itself,
///  or handed the stage a task whose number nothing else held,
///  so a stage that sent its signals by number would have kept every one of them green.
///  The window the reuse falls into is the stage's own wait,
///  which a control hands in as a closure:
///  the pinned task ignores `SIGTERM`,
///  the closure ends it and starts a task holding its number,
///  and the kernel's own answer that the pinned task ended is stated away,
///  with `state_the_task_has_not_ended`,
///  because no control can make the kernel withhold that answer.
///  The body runs in a PID namespace of its own,
///  for the same reason `a_pinned_childs_number_is_taken` does.
///  The pinned task is one process and no shell behind it:
///  the kernel keeps a number out of a new task's reach while any process group it named is still alive
///  (`alloc_pid`'s reservation fails with `EEXIST` while the namespace's identifier holds that number),
///  so a sleep the shell left behind would hold the number the taker is asked for.
#[test]
fn a_signal_goes_to_the_pinned_process_and_not_to_a_task_that_took_its_number() {
    // What: the run's own statement that this control ran outside the container which reads it.
    // Why: the same statement the pin control beside it reads, for the second control of this file that mounts a procfs
    //      of a PID namespace of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (theRunStatesThisControlRanElsewhere(THE_SIGNAL_CONTROL)) return;
    // ```
    if the_run_states_this_control_ran_elsewhere(THE_SIGNAL_CONTROL) {
        return;
    }
    let output: std::process::Output = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::passed(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test: "removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::tests::the_stage_ends_nothing_whose_number_another_task_took",
            ignored: true,
            running_program: Some(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ProgramRunningTheTest {
                program: "unshare",
                arguments_before_the_test_binary: &[
                    "--user",
                    "--map-root-user",
                    "--pid",
                    "--fork",
                    "--mount",
                    "--propagation",
                    "private",
                ],
            }),
            ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        },
    );
    let said: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    for line in [
        "the proc of this pid namespace=mounted with subset=pid",
        "the pinned task=asked and still there",
        "the taker has the pinned number",
        "the stage's ending=exited-after-the-ask",
        "the stage's kills=0",
        "the taker=alive",
    ] {
        assert!(
            said.contains(line),
            "the child's own line says {line}: {said}"
        );
    }
}

/// What:
///  The inner half of `a_signal_goes_to_the_pinned_process_and_not_to_a_task_that_took_its_number`:
///  mount the procfs of this PID namespace,
///  pin a task that ignores the ask,
///  end it and reap it during the stage's own wait,
///  start a task holding its number,
///  and read what the stage did.
/// Why:
///  It runs only in the PID namespace its parent starts it in,
///  because the number has to come to another task,
///  and only a namespace this run's own user namespace owns lets this process choose a task's number.
#[test]
#[ignore = "the inner half of `a_signal_goes_to_the_pinned_process_and_not_to_a_task_that_took_its_number`, in a PID namespace of its own"]
fn the_stage_ends_nothing_whose_number_another_task_took() {
    mount_the_proc_of_this_pid_namespace();
    println!("the proc of this pid namespace=mounted with subset=pid");
    let (pinned, child): (Blocker, Child) = start_child("trap '' TERM; exec /bin/sleep 30");
    // What: the pinned task is asked, and the kernel is not allowed to say it ended, so the stage keeps it as a
    //       survivor and sends its kill.
    // Why:  the kill is the call this control is about, and the stage would send none to a task it saw end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stateTheTaskHasNotEnded();
    // ```
    monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::state_the_task_has_not_ended();
    let child_held: std::cell::RefCell<Option<Child>> = std::cell::RefCell::new(Some(child));
    let taker: std::cell::RefCell<Option<ATaskOfANumber>> = std::cell::RefCell::new(None);
    let waited: std::cell::Cell<bool> = std::cell::Cell::new(false);
    let stage: SignalStage = end_the_blockers(
        &[pinned],
        a_short_window(),
        |_duration: Duration| {
            if waited.replace(true) {
                return;
            }
            // What: the pinned task ends and is reaped here, and a task of this control's own takes its number.
            // Why:  a number the kernel has not given to another task cannot be signalled wrongly, and this is the
            //       one window the stage leaves a control: its own wait.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // held.kill(); held.wait(); taker = startAt(pinned.pid);
            // ```
            let mut held: std::cell::RefMut<'_, Option<Child>> = child_held.borrow_mut();
            let Some(mut running): Option<Child> = held.take() else {
                return;
            };
            let _killed: std::io::Result<()> = running.kill();
            let _reaped: std::io::Result<std::process::ExitStatus> =
                wait_within(running, TWO_SECONDS);
            drop(held);
            println!(
                "the pinned task=asked and still there: number={}",
                pinned.pid
            );
            let mut took: Option<ATaskOfANumber> = None;
            for _attempt in 0..TRIES_FOR_A_LATER_START_TIME {
                if let Some(stale) = took.take() {
                    stale.end();
                }
                let candidate: ATaskOfANumber = ATaskOfANumber::start(pinned.pid);
                let record: Blocker =
                    Blocker::read(pinned.pid).expect("the taker's record is read");
                if record.started == pinned.started {
                    // What: the two tasks started inside one clock tick, so this number's pair would still name the
                    //       pinned task.
                    // Why:  the control states the difference it needs, and has the number given to another task
                    //       again.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (record.started === pinned.started) { took = candidate; pause(); continue; }
                    // ```
                    took = Some(candidate);
                    std::thread::sleep(PAUSE_BEFORE_ANOTHER_TRY);
                    continue;
                }
                println!(
                    "the taker has the pinned number: number={} started={}",
                    record.pid, record.started
                );
                took = Some(candidate);
                break;
            }
            *taker.borrow_mut() = took;
        },
        || {
            return true;
        },
    );
    monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::let_the_task_end_be_noticed();
    let ending: &str = stage
        .endings
        .first()
        .map(|(_blocker, result)| return result.word())
        .unwrap_or("none");
    println!("the stage's ending={ending}");
    println!("the stage's kills={}", stage.killed());
    // What: the stage's own recorded answer comes first, because it is the one statement the kernel's timing cannot move:
    //    a stage that sent its kill by number records the pinned task as one that survived.
    // Why:  a control whose first assertion was the other task's liveness would fail or pass by how fast the kernel
    //    marked that task dead (`AGENTS.md`'s SUF).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(stage.endings).toEqual([[pinned, 'exited-after-the-ask']]);
    // ```
    assert_eq!(
        stage.endings,
        vec![(pinned, EndResult::ExitedAfterTheAsk)],
        "the stage recorded the pinned task as one that ended, because its descriptor said the number reached nothing"
    );
    let running: ATaskOfANumber = taker
        .into_inner()
        .expect("the control started a task holding the pinned number");
    assert!(
        !running.has_ended(),
        "the stage's kill ended nothing, so the task that took the pinned number is still running"
    );
    println!("the taker=alive");
    running.end();
}

//endregion
