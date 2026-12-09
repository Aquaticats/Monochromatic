//! The child helper:
//! a child started with the standard library is awaited without a thread,
//! owned through every failure after
//! its start,
//! and reaped or handed over,
//! never reported as a failed start.

use super::*;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// What:
///  `wait_within` waits for a child this control started and owns,
///  under a ceiling,
///  and ends the child at that ceiling
///  (the siblings a reader might expect:
///  `Child::wait`,
///  which waits for ever;
///  a `Duration` this file typed,
///  which would be a second guess at the same bound).
/// Why:
///  The handed-over child is a plain `std::process::Child`,
///  so its wait is this thread's and needs the crate's own ceiling rather than no end at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithin } from '../process/child-waited-for-within-a-ceiling.ts'
/// ```
use crate::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
/// What:
///  `CHILD_TEST_DEADLINE` is the crate's own bound on how long a child of a control may run before the control counts it
///  as a child that did not end (siblings:
///  `STOP_GRACE`,
///  which bounds only the reap after a kill;
///  the harness's five minutes,
///  which is not the crate's bound).
/// Why:
///  The child that ends by itself is awaited under the deadline the crate gives a test child,
///  so a child that never
///  answers fails this control by name instead of holding the module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHILD_TEST_DEADLINE } from '../testing/child-test-process.ts'
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::CHILD_TEST_DEADLINE;
use std::process::{
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// A shell child that sleeps `seconds` and exits with `code`.
/// A shell is the one program every host has.
/// The child is started with `test_support::spawn_owned`,
/// so the test thread's fixtures end it however the test ends.
fn sleeper(
    seconds: &str,
    code: i32,
) -> std::process::Child {
    let mut command: Command = Command::new("/bin/sh");
    command
        .arg("-c")
        .arg(format!("sleep {seconds}; exit {code}"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
        .expect("the shell starts");
}

/// Whether a process with this id still exists (a zombie still does).
fn exists(pid: u32) -> bool {
    return std::path::Path::new(format!("/proc/{pid}").as_str()).exists();
}

/// Every way the helper can fail after the start,
/// plus none.
const ALL_FAILURES: &[InjectedFailure] = &[
    InjectedFailure::None,
    InjectedFailure::PidfdOpen,
    InjectedFailure::Registration,
];

/// A child that exits is awaited and its status comes back,
/// whatever failed after its start.
#[test]
fn a_child_that_exits_gives_its_status_after_every_failure_after_the_start() {
    for &failure in ALL_FAILURES {
        let status = run_on_runtime(async {
            let mut owned: OwnedChild = adopt_with(sleeper("0.05", 3), failure);
            // What: `tokio::time::timeout(CHILD_TEST_DEADLINE, owned.wait())` waits for the adopted child no longer than
            //  the deadline a child of a control is given, and answers the wait's own result when it ends in time.
            // Why:  a child that never answers must fail this control at that deadline with its own name instead of holding
            //  every other test of the module.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return await withDeadline(CHILD_TEST_DEADLINE, owned.wait());
            // ```
            return tokio::time::timeout(CHILD_TEST_DEADLINE, owned.wait())
                .await
                .expect("the child ends inside CHILD_TEST_DEADLINE");
        })
        .expect("the runtime")
        .expect("the wait");
        assert_eq!(status.code(), Some(3), "{failure:?}");
    }
}

/// After a failure the helper still owns a live child:
/// it was not reported failed,
/// it is not lost,
/// and it can be reaped.
#[test]
fn a_failure_after_the_start_leaves_the_live_child_owned_and_reapable() {
    for failure in [InjectedFailure::PidfdOpen, InjectedFailure::Registration] {
        let child = sleeper("5", 0);
        let pid: u32 = child.id();
        let mut owned: OwnedChild = adopt_with(child, failure);
        assert!(
            exists(pid),
            "{failure:?}: the child must be alive and owned"
        );
        assert_eq!(owned.id(), pid);
        owned.end_and_reap();
        assert!(
            !exists(pid),
            "{failure:?}: the child must be reaped, not left a zombie or running"
        );
    }
}

/// Dropping an owned live child ends and reaps it,
/// so the caller's cleanup never runs beside a live child.
#[test]
fn dropping_an_owned_live_child_ends_and_reaps_it() {
    let child = sleeper("5", 0);
    let pid: u32 = child.id();
    drop(adopt_with(child, InjectedFailure::None));
    assert!(!exists(pid));
}

/// A child handed back is the caller's again and is not ended when the helper goes.
#[test]
fn a_handed_over_child_is_not_ended_by_the_helper() {
    let child = sleeper("0.3", 0);
    let pid: u32 = child.id();
    let back: std::process::Child = adopt_with(child, InjectedFailure::None).into_std();
    assert!(exists(pid));
    // What: `wait_within(back, CHILD_TEST_DEADLINE)` collects the handed-over child's status, ending it at the deadline.
    // Why:  the caller's own wait is a wait of this control, and a child that never ends must not hold the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(waitWithin(back, CHILD_TEST_DEADLINE).expect('the caller waits').success());
    // ```
    assert!(
        wait_within(back, CHILD_TEST_DEADLINE)
            .expect("the caller waits")
            .success()
    );
}

/// Waiting uses no thread of its own:
/// many children are awaited at once on a current-thread runtime,
/// in about the time of one.
#[test]
fn many_children_are_awaited_at_once_without_a_thread_each() {
    let started: Instant = Instant::now();
    let count: usize = 8;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a current-thread runtime");
    let local = tokio::task::LocalSet::new();
    let statuses: Vec<std::process::ExitStatus> = runtime.block_on(local.run_until(async {
        let mut handles = Vec::new();
        for _ in 0..count {
            let mut owned: OwnedChild = adopt_with(sleeper("0.4", 0), InjectedFailure::None);
            handles.push(tokio::task::spawn_local(async move {
                // What: `tokio::time::timeout` bounds this task's wait on its child by `CHILD_TEST_DEADLINE`.
                // Why:  eight children awaited at once must each fail by name at the crate's deadline rather than hold
                //  the runtime and the module.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // handles.push(spawnLocal(() => withDeadline(CHILD_TEST_DEADLINE, owned.wait())));
                // ```
                return tokio::time::timeout(CHILD_TEST_DEADLINE, owned.wait())
                    .await
                    .expect("the child ends inside CHILD_TEST_DEADLINE");
            }));
        }
        let mut done = Vec::new();
        for handle in handles {
            done.push(handle.await.expect("the task").expect("the wait"));
        }
        return done;
    }));
    assert_eq!(statuses.len(), count);
    assert!(
        started.elapsed() < Duration::from_millis(400) * 4,
        "the waits ran one after another: {:?}",
        started.elapsed()
    );
}
