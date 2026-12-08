//! Controls for the sweep after a stopped push:
//! its wait for the rest of the tree ends at the ceiling of a stop.

use super::*;

/// The sweep's wait for the rest of the tree ends at the ceiling of a stop,
/// so a descendant that never ends leaves no task waking for the life of the service.
#[test]
fn the_sweep_waits_for_the_tree_no_longer_than_the_ceiling_of_a_stop() {
    let running: Vec<TreeMember> = i32::try_from(std::process::id())
        .ok()
        .and_then(member_of)
        .into_iter()
        .collect();
    assert!(
        !running.is_empty(),
        "this process is a member of its own tree"
    );
    let never: bool = crate::foundation::lazy_runtime::run_on_runtime(wait_until_gone(
        running.as_slice(),
        Duration::ZERO,
    ))
    .expect("the runtime runs the wait");
    assert!(
        !never,
        "a tree that keeps running is left at the ceiling instead of being waited for for ever"
    );
    // The control: the same wait answers at once for a tree that is gone, so the ceiling above is what ended it.
    let at_once: bool =
        crate::foundation::lazy_runtime::run_on_runtime(wait_until_gone(&[], Duration::ZERO))
            .expect("the runtime runs the wait");
    assert!(at_once, "a tree that is already gone ends the wait");
}

/// What:
///  The sweep's wait for the child it was handed ends at the ceiling of a stop too,
/// and the child is left to the kernel
///  instead of holding the task.
/// Why:
///   A killed push in uninterruptible I/O is never reaped by the kernel until it is released,
/// so a task that
///  awaited it for as long as that takes is a task that may never end,
/// and the locks of the stopped push would never be
///  swept.
/// The fixture ignores the polite stop and sleeps far past the control's ceiling.
#[test]
fn the_sweep_gives_up_on_a_child_the_kernel_does_not_release() {
    let child: std::process::Child = crate::testing::test_support::spawn_owned(
        std::process::Command::new("sh")
            .arg("-c")
            .arg("exec sleep 20"),
    )
    .expect("a child to hand over");
    let id: u32 = child.id();
    let ceiling: Duration = Duration::from_millis(300);
    ceiling_for_a_child_in_a_control(id, ceiling);
    let locks: LockLedger = LockLedger::before_start(&std::process::Command::new("true"));
    let sweeping: tokio::task::JoinHandle<()> =
        sweep_after_exit(child, Vec::new(), locks).expect("the runtime has a worker to sweep with");
    let began: std::time::Instant = std::time::Instant::now();
    let ended: Result<(), tokio::time::error::Elapsed> =
        crate::foundation::lazy_runtime::run_on_runtime(async move {
            return tokio::time::timeout(Duration::from_secs(10), sweeping)
                .await
                .map(|_joined| {});
        })
        .expect("the runtime runs the wait");
    let waited: Duration = began.elapsed();
    assert!(
        ended.is_ok(),
        "the sweep ended instead of waiting for a child the kernel holds: {waited:?}"
    );
    assert!(
        waited >= ceiling,
        "it gave the child its ceiling: {waited:?}"
    );
    // The child the sweep left is this test's own and is ended here; a failure means it already ended.
    // SAFETY: `kill` takes no pointers, and the number is this test's own child, which this test has not reaped.
    unsafe { libc::kill(i32::try_from(id).unwrap_or(0), libc::SIGKILL) };
}

/// What:
///  A child a sweep could not collect is kept,
/// and the next round collects it once the kernel has released it.
/// Why:
///   Dropping the handle reaps nothing:
/// a child that exits after its stop was reported stays a zombie for the life of
///  the service,
/// so the handle is kept and a later round takes the exit with a non-blocking wait.
#[test]
fn a_child_left_behind_is_collected_by_a_later_round() {
    let child: std::process::Child = crate::testing::test_support::spawn_owned(
        std::process::Command::new("sh")
            .arg("-c")
            .arg("exec sleep 0.2"),
    )
    .expect("a child to hand over");
    let id: u32 = child.id();
    ceiling_for_a_child_in_a_control(id, Duration::from_millis(50));
    let locks: LockLedger = LockLedger::before_start(&std::process::Command::new("true"));
    let sweeping: tokio::task::JoinHandle<()> =
        sweep_after_exit(child, Vec::new(), locks).expect("the runtime has a worker to sweep with");
    crate::foundation::lazy_runtime::run_on_runtime(async move {
        let _ended: Result<Result<(), tokio::task::JoinError>, tokio::time::error::Elapsed> =
            tokio::time::timeout(Duration::from_secs(10), sweeping).await;
    })
    .expect("the runtime runs the wait");
    // The child ends after the sweep gave up on it. A round collects it, here or in another test of this process, so what is
    //  asked is the state a later round leaves, not which round did it.
    std::thread::sleep(Duration::from_millis(400));
    let table: std::path::PathBuf = std::path::PathBuf::from(format!("/proc/{id}"));
    let collected: usize = reap_abandoned_children();
    assert!(
        !table.exists(),
        "the child the sweep left was collected by a round instead of staying a zombie ({collected} were collected here)"
    );
}

/// What:
///  A child with one child of its own,
///  which is the shape a Git step that starts a helper has:
///  the shell waits for a `sleep` and prints its number,
///  so the control knows both processes it must find gone.
/// Why:
///  A stop that ended only the leader would leave the helper holding the step's output open,
///  and the two stops this control compares must end the same processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [leader, helper] = sh('-c', 'sleep 600 & echo $!; wait');
/// ```
fn a_child_with_one_of_its_own() -> (std::process::Child, i32) {
    let mut leader: std::process::Child = crate::testing::test_support::spawn_owned(
        std::process::Command::new("sh")
            .args(["-c", "sleep 600 & echo $!; wait"])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped()),
    )
    .expect("a child with one of its own");
    let mut printed: String = String::new();
    std::io::BufRead::read_line(
        &mut std::io::BufReader::new(leader.stdout.take().expect("piped stdout")),
        &mut printed,
    )
    .expect("the helper's number");
    let helper: i32 = printed.trim().parse().expect("a process number");
    return (leader, helper);
}

/// Whether a process number names no process any more,
/// which a process that ended and one that was never there both look like.
fn is_gone(number: i32) -> bool {
    return crate::process::process_tree::member_read(number)
        == crate::process::process_tree::MemberRead::Gone;
}

/// What:
///  The library's own stop of a child it owns ends the same processes within the same grace as the program's stop of a
///  push.
/// Why:
///   The wait that owns a child calls the library's stop now and no longer the program's,
///  so what a stop ends and how long it is given must not have moved with it:
///  each arm starts the same shape and both arms must find the leader and its helper gone,
///  having spent no more than the graces every stop of this crate is bounded by.
///  The arms alternate inside one control,
///  so a host that is busier for one of them is the control's own measured difference
///  rather than two runs' apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const stop of ['the-program-stop', 'the-library-stop']) { const [leader, helper] = aChildWithOneOfItsOwn(); const began = now(); await stop(leader); expect(now() - began).toBeLessThan(STOP_GRACE * 3); expect(gone(leader)).toBe(true); expect(gone(helper)).toBe(true); }
/// ```
#[cfg(target_os = "linux")]
#[test]
fn both_stops_of_a_child_s_tree_end_the_same_processes_within_the_same_grace() {
    // What: Each arm's name, so a failure says which of the two stops left a process behind.
    // Why:  A red that named only the shape would leave a reader guessing which stop moved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const arm of ['the program stop', 'the library stop'])
    // ```
    for arm in ["the program stop", "the library stop"] {
        // What: The grace every stop of this crate gives a child before it kills it, which this library holds.
        // Why:  Both stops are bounded by it, so the control asks each arm's spend against one figure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const grace = STOP_GRACE;
        // ```
        let grace: Duration = crate::push::child_watch_clock_marks_and_stopping::STOP_GRACE;
        let (leader, helper): (std::process::Child, i32) = a_child_with_one_of_its_own();
        // The leader's own number, read before the stop so the control can ask about it afterwards.
        let leader_number: i32 =
            i32::try_from(leader.id()).expect("a process number of the leader");
        // How long this arm's stop took, which both stops bound by the same graces.
        let began: std::time::Instant = std::time::Instant::now();
        crate::foundation::lazy_runtime::run_on_runtime(async move {
            if arm == "the program stop" {
                stop_push(adopt(leader), grace, LockLedger::none()).await;
            } else {
                crate::push::child_watch_clock_marks_and_stopping::stop_owned_child(
                    adopt(leader),
                    None,
                )
                .await;
            }
        })
        .expect("the runtime runs the stop");
        let waited: Duration = began.elapsed();
        assert!(
            waited < grace + grace + grace,
            "{arm} spent longer than the graces every stop of this crate is bounded by: {waited:?}"
        );
        // What: How long the control gives a signalled process to disappear before it calls it left running.
        // Why:  A signal is delivered before the kernel has ended the process, so the question is asked for a while and
        //       not at the instant the stop answered.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const settle = STOP_GRACE;
        // ```
        let settle: Duration = grace;
        let settle_until: std::time::Instant = std::time::Instant::now() + settle;
        while !(is_gone(leader_number) && is_gone(helper))
            && std::time::Instant::now() < settle_until
        {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(
            is_gone(leader_number),
            "{arm} left the child it was given running: {leader_number}"
        );
        assert!(
            is_gone(helper),
            "{arm} left the process below its child running: {helper}"
        );
    }
}
