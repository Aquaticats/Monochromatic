//! The tests of the deadline.

use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
use std::time::Duration;

use super::Deadline;

#[test]
fn a_deadline_passes_at_its_bound_and_says_what_is_left_before_it() {
    let spent: Deadline = Deadline::after(Duration::ZERO);
    assert!(spent.passed());
    assert_eq!(spent.remaining(), Duration::ZERO);
    let ahead: Deadline = Deadline::after(Duration::from_secs(600));
    assert!(!ahead.passed());
    assert!(ahead.remaining() > Duration::from_secs(590));
}

#[test]
fn a_test_can_tell_a_deadline_when_to_pass() {
    static TOLD: AtomicBool = AtomicBool::new(false);
    let deadline: Deadline = Deadline::passing_when(&TOLD);
    assert!(!deadline.passed());
    TOLD.store(true, Ordering::SeqCst);
    assert!(deadline.passed());
}
