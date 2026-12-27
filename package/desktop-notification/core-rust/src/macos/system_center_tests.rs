//! Test of the bound on a wait for the system.
//! The calls on the system itself cannot run here:
//! the test binary is in no app bundle.

/// Imports the clock that times the wait.
use std::time::Instant;

use super::*;

use monochromatic_waiting_in_tests::A_HANG;

#[test]
fn an_answer_that_never_comes_ends_at_the_bound() {
    // The sender is kept, so only the bound can end the wait.
    let (_sender, receiver) = mpsc::channel::<()>();
    let (ended_sender, ended) = mpsc::channel();
    let started = Instant::now();
    std::thread::spawn(move || {
        let _ = ended_sender.send(answered(&receiver));
    });
    let outcome = ended
        .recv_timeout(A_HANG)
        .expect("the bound ends the wait for an answer that never comes");
    assert!(
        matches!(outcome, Err(NotificationError::NoAnswer(_))),
        "{outcome:?}"
    );
    assert!(
        started.elapsed() >= ANSWER_BOUND,
        "the wait ended before the bound"
    );
}
