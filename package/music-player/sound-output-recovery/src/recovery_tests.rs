//! Tests of the waits and the telling;
//! the points in time are handed in.

use super::{
    FIRST_RETRY_WAIT,
    LONGEST_RETRY_WAIT,
    Recovery,
    SETTLE_AFTER_LOSS,
    TELL_AFTER,
};
use std::time::{
    Duration,
    Instant,
};

#[test]
fn waits_double_up_to_the_longest() {
    let start = Instant::now();
    let mut recovery = Recovery::starting_at(start, Duration::ZERO);
    let mut due = start;
    let mut wait = FIRST_RETRY_WAIT;
    while wait < LONGEST_RETRY_WAIT * 2 {
        assert!(recovery.is_due(due));
        recovery.refused(due);
        let held = wait.min(LONGEST_RETRY_WAIT);
        assert!(!recovery.is_due(due + held - Duration::from_nanos(1)));
        due += held;
        wait *= 2;
    }
}

#[test]
fn a_person_is_told_once_after_the_output_stayed_away() {
    let start = Instant::now();
    let mut recovery = Recovery::starting_at(start, SETTLE_AFTER_LOSS);
    assert_eq!(
        recovery.take_due_telling(start + TELL_AFTER - Duration::from_nanos(1)),
        None
    );
    assert_eq!(recovery.take_due_telling(start + TELL_AFTER), Some(false));
    assert_eq!(recovery.take_due_telling(start + TELL_AFTER * 2), None);
}

#[test]
fn asking_starts_the_waits_over_and_is_answered_in_the_app() {
    let start = Instant::now();
    let mut recovery = Recovery::starting_at(start, Duration::ZERO);
    recovery.refused(start);
    recovery.refused(start);
    recovery.mark_told();
    recovery.ask_again(start + Duration::from_nanos(1));
    assert!(recovery.is_due(start + Duration::from_nanos(1)));
    assert_eq!(
        recovery.take_due_telling(start + TELL_AFTER * 2),
        Some(true)
    );
}

#[test]
fn a_press_does_not_cut_the_settling_short() {
    let start = Instant::now();
    let mut recovery = Recovery::starting_at(start, SETTLE_AFTER_LOSS);
    recovery.ask_again(start);
    assert!(recovery.is_settling(start));
    assert!(!recovery.is_due(start));
}

#[test]
fn a_ready_default_tries_at_once_and_the_waits_begin_only_after_a_refusal() {
    let start = Instant::now();
    let mut recovery = Recovery::starting_ready(start);
    assert!(recovery.is_due(start), "the ready default is tried at once");
    recovery.refused(start);
    assert!(!recovery.is_due(start + FIRST_RETRY_WAIT - Duration::from_nanos(1)));
    assert!(recovery.is_due(start + FIRST_RETRY_WAIT));
}
