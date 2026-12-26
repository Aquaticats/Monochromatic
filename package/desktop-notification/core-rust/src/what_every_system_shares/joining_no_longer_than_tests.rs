//! Tests of the bounded wait for a thread

/// Import the module under test.
use super::*;
/// Import the channel that holds a thread back.
use std::sync::mpsc;

#[test]
fn a_thread_that_does_not_end_is_left_after_the_stated_time() {
    let (release, held) = mpsc::channel::<()>();
    let stuck = thread::spawn(move || {
        let _ = held.recv_timeout(Duration::from_secs(20));
    });
    let started = Instant::now();
    assert!(join_within(stuck, Duration::from_millis(50)).is_none());
    assert!(started.elapsed() < Duration::from_secs(10));
    let _ = release.send(());
}

#[test]
fn a_thread_that_ends_gives_its_result() {
    let ended = thread::spawn(|| {});
    assert!(matches!(
        join_within(ended, Duration::from_secs(5)),
        Some(Ok(()))
    ));
}
