//! Controls for the pidfd check a holder process's end is learned from.
use super::{
    a_holder_process_ended,
    every_scanned_holder_ended,
    holder_process_numbers,
};
use std::path::PathBuf;

#[test]
fn a_live_process_has_not_ended_and_a_waited_child_has() {
    let mut child = std::process::Command::new("sleep")
        .arg("10")
        .spawn()
        .expect("a child starts");
    let pid: u32 = child.id();
    assert!(
        !a_holder_process_ended(pid),
        "a running child is not reported ended"
    );
    child.kill().expect("the child is killed");
    let _status = child.wait().expect("the child is waited for");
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
    assert!(
        !every_scanned_holder_ended(&[]),
        "an empty list proves nothing ended"
    );
}
