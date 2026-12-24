//! Tests of `notifier_thread.rs`.

use std::sync::mpsc;
use std::time::{
    Duration,
    Instant,
};

use super::*;
use crate::what_every_system_shares::joining_no_longer_than::NOTIFIER_END_WAIT;

#[test]
fn a_shutdown_delivers_what_was_sent_and_the_stop_message() {
    let (seen, told) = mpsc::channel::<u8>();
    let thread = NotifierThread::spawn("test-notifier", move |receiver| {
        while let Ok(input) = receiver.recv() {
            let _ = seen.send(input);
            if input == 0 {
                break;
            }
        }
    });
    thread.send(7);
    thread.shutdown(0);
    assert_eq!(told.try_iter().collect::<Vec<_>>(), vec![7, 0]);
}

#[test]
fn a_shutdown_leaves_a_stuck_thread_after_the_stated_time() {
    let (release, held) = mpsc::channel::<()>();
    let thread = NotifierThread::<u8>::spawn("test-stuck", move |_receiver| {
        let _ = held.recv_timeout(Duration::from_secs(20));
    });
    let started = Instant::now();
    thread.shutdown(0);
    assert!(started.elapsed() < NOTIFIER_END_WAIT + Duration::from_secs(5));
    let _ = release.send(());
}
