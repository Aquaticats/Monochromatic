//! Tests of the bounded wait for a thread

/// Import the module under test.
use super::*;
/// Import the channel that holds a thread back.
use std::sync::mpsc;

use monochromatic_waiting_in_tests::A_HANG;

#[test]
fn a_thread_that_does_not_end_is_left_after_the_stated_time() {
    let (release, held) = mpsc::channel::<()>();
    let stuck = thread::spawn(move || {
        let _ = held.recv();
    });
    let announced: Duration = Duration::from_millis(50);
    let (result_sender, result) = mpsc::channel();
    let handle = thread::spawn(move || {
        let started = Instant::now();
        let outcome = join_within(stuck, announced);
        let _ = result_sender.send((outcome.is_none(), started.elapsed()));
    });
    let (left, elapsed) = result
        .recv_timeout(A_HANG)
        .expect("join_within gives up while the thread is held");
    handle.join().expect("the waiting thread ends");
    assert!(left);
    assert!(elapsed >= announced, "left before the stated time");
    let _ = release.send(());
}

#[test]
fn a_thread_that_ends_gives_its_result() {
    let ended = thread::spawn(|| {});
    assert!(matches!(join_within(ended, A_HANG), Some(Ok(()))));
}
