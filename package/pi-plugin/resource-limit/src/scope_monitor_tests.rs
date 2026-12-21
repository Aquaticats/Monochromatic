//! The monitor starts no subprocess before receiving one matching reply.

use super::{await_start, counter, delta, membership};
use std::io::Write as _;
use std::os::unix::net::UnixStream;

#[test]
fn an_unavailable_counter_is_not_evidence_of_a_memory_kill() {
    assert_eq!(counter("oom_kill 1\n", "oom"), None);
    assert_eq!(counter("oom_kill broken\n", "oom_kill"), None);
    assert_eq!(delta("", "oom 1", "oom"), "-");
    assert_eq!(delta("oom 1", "", "oom"), "-");
    assert_eq!(delta("oom 2", "oom 1", "oom"), "-");
    assert_eq!(delta("oom 2", "oom 2", "oom"), "0");
    assert_eq!(delta("oom 2", "oom 3", "oom"), "1");
}

#[test]
fn the_scope_and_its_parent_must_both_match() {
    let path = "/pi-resource-test.slice/test.scope";
    let records = format!("1:cpu:/ignored\n0::{path}\n");
    assert_eq!(membership(&records, path).expect("the exact cgroup"), path);
    assert!(membership(&records, "/other.slice/test.scope").is_err());
    assert!(membership("1:cpu:/ordinary", "/ordinary").is_err());
    assert!(membership("0::/../other", "/../other").is_err());
    assert!(membership("0::relative", "relative").is_err());
}

#[test]
fn a_stale_or_incomplete_reply_cannot_start_work() {
    for bytes in ["start previous\n", "start cur", ""] {
        let (mut client, mut controller) = UnixStream::pair().expect("a local channel");
        controller.write_all(bytes.as_bytes()).expect("reply");
        drop(controller);
        assert!(await_start(&mut client, "current").is_err());
    }
}

#[test]
fn the_launch_requires_its_own_complete_confirmation() {
    let (mut client, mut controller) = UnixStream::pair().expect("a local channel");
    controller.write_all(b"start current\n").expect("reply");
    await_start(&mut client, "current").expect("start once");
    drop(controller);
    assert!(await_start(&mut client, "current").is_err());
}
