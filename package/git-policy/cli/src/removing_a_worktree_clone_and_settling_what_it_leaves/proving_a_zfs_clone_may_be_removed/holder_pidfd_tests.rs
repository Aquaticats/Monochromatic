//! Controls for the pidfd check a holder process's end is learned from.
use super::{
    a_holder_process_ended,
    holder_process_numbers,
    open_the_holder_pidfds,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::path::PathBuf;
use std::time::Duration;

/// The ceiling the controls give the child they end and reap.
const CHILD_END_CEILING: Duration = Duration::from_secs(10);

#[test]
fn a_live_process_has_not_ended_and_a_waited_child_has() {
    let mut command = std::process::Command::new("sleep");
    command.arg("10");
    let mut child = spawn_owned(&mut command).expect("a child starts");
    let pid: u32 = child.id();
    assert!(
        !a_holder_process_ended(pid),
        "a running child is not reported ended"
    );
    child.kill().expect("the child is killed");
    let _status = wait_within(child, CHILD_END_CEILING).expect("the child is waited for");
    assert!(
        a_holder_process_ended(pid),
        "a child that has ended is reported ended by its pidfd"
    );
}

#[test]
fn holder_task_paths_give_the_process_numbers_after_proc() {
    let tasks: Vec<PathBuf> = vec![
        PathBuf::from("/proc/1234/task/1234"),
        PathBuf::from("/proc/99/task/100"),
        PathBuf::from("/proc/1234/task/1240"),
    ];
    assert_eq!(holder_process_numbers(tasks.as_slice()), vec![99, 1234]);
}

/// The blocking wait on a seen holder's pidfd wakes when that process ends.
#[test]
fn waiting_on_seen_holder_pidfds_returns_once_the_process_ends() {
    let mut command = std::process::Command::new("sleep");
    command.arg("30");
    let mut child = spawn_owned(&mut command).expect("a child starts");
    let task = PathBuf::from(format!("/proc/{}/task/{}", child.id(), child.id()));
    let opened =
        open_the_holder_pidfds(std::slice::from_ref(&task)).expect("a live child's pidfd opens");
    assert!(
        !opened.all_have_ended(),
        "a running child's pidfd is not readable yet"
    );
    let (ended_sender, ended_receiver) = std::sync::mpsc::channel::<()>();
    let waiting = std::thread::spawn(move || {
        opened.wait_until_all_ended();
        let _sent = ended_sender.send(());
    });
    assert!(
        matches!(
            ended_receiver.recv_timeout(std::time::Duration::from_millis(50)),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout)
        ),
        "the wait does not return while the child still runs"
    );
    child.kill().expect("the child is killed");
    let _status = wait_within(child, CHILD_END_CEILING).expect("the child is waited for");
    ended_receiver
        .recv_timeout(CHILD_END_CEILING)
        .expect("the waiter wakes when the child ends");
    waiting.join().expect("the waiter thread ends");
}
