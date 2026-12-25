//! Test of the bound on a wait for the system.
//! The calls on the system itself cannot run here:
//! the test binary is in no app bundle.

/// Imports the clock that times the wait.
use std::time::Instant;

use super::*;

#[test]
fn an_answer_that_never_comes_ends_at_the_bound() {
    // The sender is kept, so only the bound can end the wait.
    let (_sender, receiver) = mpsc::channel::<()>();
    let started = Instant::now();
    let outcome = answered(&receiver);
    assert!(
        matches!(outcome, Err(NotificationError::NoAnswer(_))),
        "{outcome:?}"
    );
    assert!(started.elapsed() >= ANSWER_BOUND && started.elapsed() < ANSWER_BOUND * 3);
}
