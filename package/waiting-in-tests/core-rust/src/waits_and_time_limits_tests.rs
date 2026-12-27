//! What:
//!  Tests both sides of the hang limit's waits and of the measured-time limit.
//! Why:
//!  A wait that never fails would hang a suite,
//!  and a limit that never fails would pass a slow test;
//!  each failing side is handed a short limit so the suite takes no minutes.

/// Import the crate-internal limit form that takes whether the build is optimized.
use super::measured_time_limits::hold_to_the_limit_when;
/// Import the crate-internal forms that take a limit,
/// which the failing sides hand a short one to.
use super::waits_and_time_limits::{
    returns_while_held_within,
    returns_within_a_hang_within,
    wait_for_within,
    wait_until_within,
};
/// Import the hang limit and the public waits.
use super::{
    A_HANG,
    hold_to_the_limit,
    returns_while_held,
    returns_within_a_hang,
    wait_for,
    wait_until,
};
/// The panic catching that reads a failing side's message.
use std::panic::{
    AssertUnwindSafe,
    catch_unwind,
};
/// The channels that release a blocked action after its failure.
use std::sync::mpsc;
/// The spans the short limits use.
use std::time::Duration;

/// The short limit a failing side waits under,
/// far below `A_HANG` so no test waits minutes.
const SHORT_LIMIT: Duration = Duration::from_millis(20);

/// What it waited for,
/// written into the failing side's message.
const WHAT: &str = "the test state";

/// What:
///  A wait returns as soon as its state already holds.
/// Why:
///  The passing side must not sleep out the hang limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let calls = 0;
/// waitUntil('the state', () => { calls += 1; return true; });
/// assert(calls === 1);
/// ```
#[test]
fn a_state_that_holds_returns_from_the_wait_at_once() {
    let mut calls: usize = 0;
    wait_until(WHAT, || {
        calls += 1;
        return true;
    });
    assert_eq!(calls, 1);
}

/// What:
///  A state that never holds fails the wait,
///  naming what it waited for.
/// Why:
///  A wait that never fails would hang a test for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => waitUntilWithin(20, 'the state', () => false)).toThrow('the state');
/// ```
#[test]
fn a_state_that_never_holds_fails_naming_what_it_waited_for() {
    let failed = catch_unwind(AssertUnwindSafe(|| {
        wait_until_within(SHORT_LIMIT, WHAT, || return false);
    }))
    .expect_err("the wait gives up");
    let message = failed
        .downcast_ref::<String>()
        .expect("the assertion message is a string");
    assert!(message.contains(WHAT), "{message}");
}

/// What:
///  A look that finds an answer returns its value at once.
/// Why:
///  The passing side must give back what the look found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(waitFor('the answer', () => 7) === 7);
/// ```
#[test]
fn a_look_that_finds_an_answer_returns_it_at_once() {
    let found: i32 = wait_for(WHAT, || return Some(7));
    assert_eq!(found, 7);
}

/// What:
///  A look that never finds an answer fails the wait,
///  naming what it waited for.
/// Why:
///  A look that waits for ever would hang a test for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => waitForWithin(20, 'the answer', () => undefined)).toThrow('the answer');
/// ```
#[test]
fn a_look_that_never_finds_an_answer_fails_naming_what_it_waited_for() {
    let failed = catch_unwind(AssertUnwindSafe(|| {
        let _found: i32 = wait_for_within(SHORT_LIMIT, WHAT, || return None);
    }))
    .expect_err("the wait gives up");
    let message = failed
        .downcast_ref::<String>()
        .expect("the assertion message is a string");
    assert!(message.contains(WHAT), "{message}");
}

/// What:
///  An action that returns before the limit gives its answer back.
/// Why:
///  A call that does not wait for a silent stand-in must pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(returnsWithinAHang('the answer', () => 9) === 9);
/// ```
#[test]
fn an_action_that_returns_within_the_hang_gives_its_answer() {
    let answer: i32 = returns_within_a_hang(WHAT, || return 9);
    assert_eq!(answer, 9);
}

/// What:
///  An action that outlasts its limit fails the wait,
///  naming what it waited for,
///  and is let go afterwards.
/// Why:
///  A call that waits for a silent stand-in must fail instead of hanging.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => returnsWithinAHangWithin(20, 'the answer', () => sleep(200))).toThrow('the answer');
/// ```
#[test]
fn an_action_that_outlasts_its_limit_fails_naming_what_it_waited_for() {
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let failed = catch_unwind(AssertUnwindSafe(|| {
        let _answer: i32 = returns_within_a_hang_within(SHORT_LIMIT, WHAT, move || {
            let _ = release_rx.recv();
            return 9;
        });
    }))
    .expect_err("the wait gives up");
    let message = failed
        .downcast_ref::<String>()
        .expect("the panic message is a string");
    assert!(message.contains(WHAT), "{message}");
    let _ = release_tx.send(());
}

/// What:
///  An action that returns while the stand-in stays held passes,
///  and the release is not called.
/// Why:
///  A call that does not wait for the stand-in must pass while it stays held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let released = false;
/// assert(returnsWhileHeld('the answer', () => { released = true; }, () => 11) === 11);
/// assert(!released);
/// ```
#[test]
fn an_action_that_returns_while_held_passes_without_releasing() {
    let released = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = std::sync::Arc::clone(&released);
    let answer: i32 = returns_while_held(
        WHAT,
        move || {
            flag.store(true, std::sync::atomic::Ordering::SeqCst);
        },
        || return 11,
    );
    assert_eq!(answer, 11);
    assert!(!released.load(std::sync::atomic::Ordering::SeqCst));
}

/// What:
///  An action that outlasts the held limit is released at the limit and fails,
///  naming what it waited for.
/// Why:
///  A call that waits for the held stand-in must fail instead of hanging.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => returnsWhileHeldWithin(20, 'the answer', release, () => wait(released))).toThrow('the answer');
/// ```
#[test]
fn an_action_that_outlasts_the_held_limit_is_released_and_fails() {
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let failed = catch_unwind(AssertUnwindSafe(|| {
        let _answer: i32 = returns_while_held_within(
            SHORT_LIMIT,
            WHAT,
            move || {
                let _ = release_tx.send(());
            },
            move || {
                let _ = release_rx.recv();
                return 11;
            },
        );
    }))
    .expect_err("the wait gives up");
    let message = failed
        .downcast_ref::<String>()
        .expect("the panic message is a string");
    assert!(message.contains(WHAT), "{message}");
}

/// What:
///  An ordinary build prints a time that passed its limit and does not fail.
/// Why:
///  D184 holds that a time decides nothing in the ordinary suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdToTheLimitWhen(false, 2, 1, 'the step'); // prints and returns
/// ```
#[test]
fn the_ordinary_build_prints_a_time_over_its_limit_and_goes_on() {
    hold_to_the_limit_when(false, SHORT_LIMIT + SHORT_LIMIT, SHORT_LIMIT, WHAT);
}

/// What:
///  An optimized build fails a time that reached its limit,
///  naming the step and both spans.
/// Why:
///  The speed job must fail a test that passed its bar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => holdToTheLimitWhen(true, 2, 1, 'the step')).toThrow('the step');
/// ```
#[test]
fn an_optimized_build_fails_a_time_that_reached_its_limit() {
    let failed = catch_unwind(AssertUnwindSafe(|| {
        hold_to_the_limit_when(true, SHORT_LIMIT, SHORT_LIMIT, WHAT);
    }))
    .expect_err("the limit fails");
    let message = failed
        .downcast_ref::<String>()
        .expect("the panic message is a string");
    assert!(message.contains(WHAT), "{message}");
}

/// What:
///  An optimized build passes a time below its limit.
/// Why:
///  A test within its bar must pass the speed job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdToTheLimitWhen(true, 1, 2, 'the step');
/// ```
#[test]
fn an_optimized_build_passes_a_time_below_its_limit() {
    hold_to_the_limit_when(true, SHORT_LIMIT, SHORT_LIMIT + SHORT_LIMIT, WHAT);
}

/// What:
///  The public limit functions exist with their public names.
/// Why:
///  Every crate's tests call them,
///  and the tests here must name them as callers do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Compiled: the items exist.
/// ```
#[test]
fn the_public_waits_answer_at_the_hang_limit() {
    assert!(A_HANG > SHORT_LIMIT);
    wait_until(WHAT, || return true);
    assert_eq!(wait_for(WHAT, || return Some(1)), 1);
    assert_eq!(returns_within_a_hang(WHAT, || return 1), 1);
    assert_eq!(returns_while_held(WHAT, || {}, || return 1), 1);
    hold_to_the_limit(Duration::ZERO, A_HANG, WHAT);
}
