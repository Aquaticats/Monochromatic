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
use crate::worktree_clone_forced_removal::namespace_owner::{
    NamespaceOwner,
    read_the_owner,
};
use std::ffi::CString;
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

/// How many tries may read a new task's group before the control calls it unowned.
/// Why:
///  A task sets its own group between the kernel's own start of it and its `exec`,
///  so a read may happen before that,
///  and the read is repeated rather than slept through for a guess.
const TRIES_FOR_THE_TASK_S_OWN_GROUP: u32 = 400;

/// The program one task of this control runs once it is started,
/// which holds still until the control ends it.
/// Why:
///  A task that waits is a task the control can read a record for and end where it chooses,
///  and `sleep` holds no stream of this run when it is started on the null device.
const THE_PROGRAM_A_TASK_RUNS: &str = "/bin/sleep";

/// The name that program is given on its own command line.
const THE_NAME_A_TASK_RUNS_UNDER: &str = "sleep";

/// How long the task waits before it would end by itself.
/// Why:
///  A task the control fails to end must not outlive the test,
///  so its hold is longer than anything the control does and shorter than a gate's own deadline.
const THE_HOLD_SECONDS: &str = "30";

/// The device the three standard streams of a task are pointed at.
/// Why:
///  A task whose output nobody reads must give this run's output pipe back by holding none (issue 6463).
const THE_NULL_DEVICE: &str = "/dev/null";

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
    let _reaped: std::io::Result<std::process::ExitStatus> = child.wait();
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
    let child: Child =
        crate::test_support::spawn_owned_quiet(&mut command).expect("a child starts");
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
    let (holder, mut child) = start_a_child_in_a_user_namespace_of_its_own();
    let owner: NamespaceOwner = wait_for_the_holders_own_user_namespace(holder.pid);
    assert!(
        owner.locked(),
        "the holder's mount namespace is owned by a user namespace of its own"
    );
    // What: the read the kind is named by: the holder's unified control-group line and this account's own number.
    // Why: a locked holder is this kind only when no service unit of this account's own user manager holds it, which is
    //  what the answer's `Err` says, and the other kind's row is the manager's stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = readFileSync(`/proc/${holder.pid}/cgroup`, 'utf8');
    // assert(theUnitOfTheAccountsManager(line, getuid()) instanceof Error);
    // ```
    let line: String = std::fs::read_to_string(format!("/proc/{}/cgroup", holder.pid))
        .expect("the holder's control-group line is read");
    let ours: u32 = unsafe { libc::getuid() };
    assert!(
        crate::process::a_locked_holders_own_unit::the_unit_of_the_accounts_manager(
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
    let _reaped: std::io::Result<std::process::ExitStatus> = child.wait();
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
    let mut child: Child =
        crate::test_support::spawn_owned_quiet(&mut command).expect("a child starts");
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
                    "--mount",
                    "--propagation",
                    "private",
                ],
            }),
            ..crate::child_test_process::ChildTest::default()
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

/// What:
///  Mount the procfs of this PID namespace at `/proc`,
///  as the restricted view `subset=pid` shows it.
/// Why:
///  Every record this control reads is a file of `/proc`
///  (`process_tree::member_read`),
///  and the numbers in it are this namespace's,
///  so the namespace's own procfs has to stand at that path before the first read.
///  The gate's container lets a user namespace mount this view and no full one:
///  podman overmounts parts of the container's `/proc`
///  (`/proc/sys` among them,
///  read-only),
///  so the kernel's visibility check refuses a full procfs mount there
///  (`proc(5)`,
///  "Mount restrictions",
///  and `doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md`).
fn mount_the_proc_of_this_pid_namespace() {
    let kind: CString = CString::new("proc").expect("a file system type holds no NUL");
    let target: CString = CString::new("/proc").expect("a path holds no NUL");
    let options: CString = CString::new("subset=pid").expect("a mount option holds no NUL");
    // SAFETY: all three values are NUL-terminated and outlive the call, and `mount` reads no other memory of ours.
    let mounted: libc::c_int = unsafe {
        libc::mount(
            std::ptr::null(),
            target.as_ptr(),
            kind.as_ptr(),
            0,
            options.as_ptr().cast(),
        )
    };
    assert_eq!(
        mounted,
        0,
        "a procfs of this PID namespace is mounted at {}: {}",
        target.to_string_lossy(),
        std::io::Error::last_os_error()
    );
}

/// What:
///  One `clone3(2)` call's arguments,
///  field for field as `linux/sched.h` lays them out.
/// Why:
///  `clone3` is the one call that takes a number for the task it starts,
///  and its arguments are one structure rather than seven separate ones,
///  so the structure is written here as the kernel reads it.
/// Gotcha:
///  The fields are 64 bits each whatever they hold,
///  and the kernel reads only as many as the size this call states.
#[derive(Default)]
#[repr(C)]
struct CloneArguments {
    /// The `CLONE_*` bits,
    /// none of which this control asks for.
    flags: u64,
    /// Where the kernel writes the new task's descriptor,
    /// which this control does not ask for.
    pidfd: u64,
    /// Where to write the new task's own thread number,
    /// which this control does not ask for.
    child_tid: u64,
    /// Where to write the new task's number in the parent,
    /// which this control does not ask for.
    parent_tid: u64,
    /// The signal the new task's end sends the parent,
    /// which is `SIGCHLD` for a child to be waited for.
    exit_signal: u64,
    /// The top of the new task's stack,
    /// which is zero because this task shares no memory with its parent.
    stack: u64,
    /// How big that stack is,
    /// which is zero for the same reason.
    stack_size: u64,
    /// The new task's thread-local storage,
    /// which this control sets nothing for.
    tls: u64,
    /// Where the numbers asked for are written,
    /// one per namespace level from the innermost out.
    set_tid: u64,
    /// How many numbers that place holds,
    /// which is one:
    /// this PID namespace's own level.
    set_tid_size: u64,
    /// The control group the new task joins,
    /// which this control names none of.
    cgroup: u64,
}

/// What:
///  A task this control started under a number it chose,
///  held by that number alone.
/// Why:
///  `clone3(2)` answers a number and no `Child`,
///  so the task is ended and waited for here,
///  and it leads a group of its own that the thread's fixtures end however the test ends.
struct ATaskOfANumber {
    /// The number this task holds in this PID namespace,
    /// which is also the number of the group it leads.
    number: i32,
}

impl ATaskOfANumber {
    /// What:
    ///  Start one task whose number in this PID namespace is `number`,
    ///  running a program that waits until the control ends it.
    /// Why:
    ///  This is how the number a task held comes to another task:
    ///  `clone3(2)`'s `set_tid` gives a task the number the caller names,
    ///  and the caller must hold `CAP_CHECKPOINT_RESTORE` in the user namespace that owns the PID namespace
    ///  (`clone3(2)`,
    ///  "set_tid"),
    ///  which the root of a user namespace the control made itself holds.
    ///  It needs no write of the namespace's counter,
    ///  and so no `/proc/sys`,
    ///  which the gate's container's procfs does not show.
    fn start(number: i32) -> ATaskOfANumber {
        // The number asked for, held in a variable of its own because the kernel reads it through the pointer below.
        let asked: libc::pid_t = number;
        // The fields this control fills: the signal the parent waits for, where the number asked for is written, and
        // that one number is asked for.
        let arguments: CloneArguments = CloneArguments {
            exit_signal: u64::try_from(libc::SIGCHLD).expect("a signal number fits"),
            set_tid: std::ptr::addr_of!(asked).addr() as u64,
            set_tid_size: 1,
            ..CloneArguments::default()
        };
        // The program, its one argument and the device its streams go to are built here, before the start, so the
        // child does nothing but hand itself to the kernel.
        let program: CString = CString::new(THE_PROGRAM_A_TASK_RUNS).expect("a path holds no NUL");
        let name: CString = CString::new(THE_NAME_A_TASK_RUNS_UNDER).expect("a name holds no NUL");
        let hold: CString = CString::new(THE_HOLD_SECONDS).expect("a duration holds no NUL");
        let null_device: CString = CString::new(THE_NULL_DEVICE).expect("a path holds no NUL");
        // What: the command line the task runs under, as the kernel reads it: each argument's text, then a null.
        // Why: `execv` takes an array of pointers closed by one null pointer, and the name is what a listing shows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const argv = [name, hold, null];
        // ```
        let argv: [*const libc::c_char; 3] = [name.as_ptr(), hold.as_ptr(), std::ptr::null()];
        // SAFETY: the arguments structure and the number it points at outlive the call, and the kernel reads no other
        // memory of ours.
        let started: libc::c_long = unsafe {
            libc::syscall(
                libc::SYS_clone3,
                std::ptr::addr_of!(arguments),
                std::mem::size_of::<CloneArguments>(),
            )
        };
        if started == 0 {
            // What: this branch is the new task: `clone3` answers zero inside it, and this process's own copy of the
            //  code goes on here, in memory of its own.
            // Why: the task leads a group of its own, dies with the thread that started it, holds no stream of this run,
            //  and becomes the waiting program.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // setpgid(0, 0); prctl(PR_SET_PDEATHSIG, SIGKILL); quiet(); execv(program, argv);
            // ```
            // SAFETY: every call here is one the kernel allows between a fork and an `exec`, and each takes only the
            // values built above.
            unsafe {
                libc::setpgid(0, 0);
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0);
                let quiet: libc::c_int = libc::open(null_device.as_ptr(), libc::O_RDWR);
                if quiet >= 0 {
                    for stream in [libc::STDIN_FILENO, libc::STDOUT_FILENO, libc::STDERR_FILENO] {
                        libc::dup2(quiet, stream);
                    }
                }
                libc::execv(program.as_ptr(), argv.as_ptr());
                libc::_exit(127);
            }
        }
        assert!(
            started > 0,
            "the kernel starts a task of the number this control asks for {number}: {}",
            std::io::Error::last_os_error()
        );
        let made: i32 = i32::try_from(started).expect("a task's number fits");
        assert_eq!(
            made, number,
            "the kernel gives the task the number this control asked for"
        );
        wait_until_it_leads_its_own_group(number);
        crate::test_process_owner::own_group_of_number(
            u32::try_from(number).expect("a task's number is not negative"),
        );
        return ATaskOfANumber {
            number,
        };
    }

    /// What:
    ///  Whether the task has ended,
    ///  which reaps it when it has.
    /// Why:
    ///  A task that took a number and is still there is what the pin's signal must not reach,
    ///  so the control asks the kernel rather than trusting the count it did.
    fn has_ended(&self) -> bool {
        let mut status: libc::c_int = 0;
        // SAFETY: `waitpid` writes the status of the task this control started into that place and touches no other
        // memory of ours.
        let answered: libc::pid_t =
            unsafe { libc::waitpid(self.number, std::ptr::addr_of_mut!(status), libc::WNOHANG) };
        return answered == self.number;
    }

    /// What:
    ///  End the task and reap it.
    /// Why:
    ///  The control ends what it started on every path,
    ///  and a task whose end was already reaped answers that it has no child left,
    ///  which is not a failure here.
    fn end(self) {
        // SAFETY: `kill` names the task this control started and touches no memory of ours.
        unsafe {
            libc::kill(self.number, libc::SIGKILL);
        }
        let mut status: libc::c_int = 0;
        // SAFETY: as in `has_ended`.
        unsafe {
            libc::waitpid(self.number, std::ptr::addr_of_mut!(status), 0);
        }
    }
}

/// What:
///  Wait,
///  bounded,
///  until the task of `number` leads the group of that number.
/// Why:
///  The task makes itself a group leader between its own start and its `exec`,
///  and the thread's fixtures end a group only by a number they were given after proving it holds a member,
///  so a read before that would register a group that names nothing.
fn wait_until_it_leads_its_own_group(number: i32) {
    for _attempt in 0..TRIES_FOR_THE_TASK_S_OWN_GROUP {
        // SAFETY: `getpgid` takes a number and touches no memory of ours.
        let group: libc::pid_t = unsafe { libc::getpgid(number) };
        if group == number {
            return;
        }
        std::thread::sleep(PAUSE_BEFORE_ANOTHER_TRY);
    }
    panic!(
        "the task {number} never led a group of its own, so nothing of this control would end it"
    );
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
    let _reaped: std::io::Result<std::process::ExitStatus> = pinned_child.wait();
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
    let output: std::process::Output = crate::child_test_process::passed(
        crate::child_test_process::ChildTest {
            exact_test: "worktree_clone_forced_removal::blocker_end::tests::the_stage_ends_nothing_whose_number_another_task_took",
            ignored: true,
            running_program: Some(crate::child_test_process::ProgramRunningTheTest {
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
            ..crate::child_test_process::ChildTest::default()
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
    crate::process::member_signalled_through_its_pidfd::state_the_task_has_not_ended();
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
            let _reaped: std::io::Result<std::process::ExitStatus> = running.wait();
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
    crate::process::member_signalled_through_its_pidfd::let_the_task_end_be_noticed();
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
