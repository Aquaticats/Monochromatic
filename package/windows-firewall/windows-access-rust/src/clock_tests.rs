//! Controls for converting a system time into Unix seconds.

/// What:
///     `use super::*;` pulls every name of `clock.rs` into this test module,
///     the functions `unix_seconds_from_system_time` and `now_unix_seconds`,
///     the `UNIX_EPOCH` value and the `SystemTime` and `AccessError` types
///     and any private helper.
/// Why:
///     The controls below convert fixed and current system times to Unix seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as clock from './clock.ts';
/// ```
use super::*;

/// What:
///     `std::time::Duration` names a span of time the test adds to the Unix epoch.
/// Why:
///     A fixed span makes the expected number exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // number of milliseconds added to `new Date(0)`.
/// ```
use std::time::Duration;

/// The Unix epoch is zero seconds and one second later is one.
#[test]
fn unix_epoch_is_zero_and_one_second_is_one() {
    // What:     `UNIX_EPOCH` is the 1970 start point, and `UNIX_EPOCH + Duration::from_secs(1)` uses `+`
    //           to move one second past it; `.expect("...")` unwraps the `Result` into the number.
    // Why:      These two points fix the scale the clock converts at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(unixSecondsFromSystemTime(new Date(0)), 0);
    // assert.equal(unixSecondsFromSystemTime(new Date(1000)), 1);
    // ```
    assert_eq!(
        unix_seconds_from_system_time(UNIX_EPOCH).expect("the epoch is a valid time"),
        0
    );
    let later: SystemTime = UNIX_EPOCH + Duration::from_secs(1);
    assert_eq!(
        unix_seconds_from_system_time(later).expect("one second after the epoch is valid"),
        1
    );
}

/// A time before 1970 is an error that keeps the standard library's message.
#[test]
fn time_before_epoch_is_refused_with_system_message() {
    // `UNIX_EPOCH - Duration::from_secs(1)` moves one second before 1970;
    // `.duration_since(...)` then fails and `.expect_err("...")` unwraps that error,
    // whose `.to_string()` is the message the caller must see.
    let early: SystemTime = UNIX_EPOCH - Duration::from_secs(1);
    let expected: String = early
        .duration_since(UNIX_EPOCH)
        .expect_err("one second before the epoch is before it")
        .to_string();
    let error: AccessError =
        unix_seconds_from_system_time(early).expect_err("before 1970 is refused");
    assert_eq!(error.message(), expected);
}

/// The current clock lies between the times read just before and just after it.
#[test]
fn now_lies_between_the_times_read_around_it() {
    // `SystemTime::now()` reads the clock;
    // `i64` is the signed 64-bit number Unix seconds are stored in.
    let before: i64 = unix_seconds_from_system_time(SystemTime::now()).expect("before is valid");
    let found: i64 = now_unix_seconds().expect("now is valid");
    let after: i64 = unix_seconds_from_system_time(SystemTime::now()).expect("after is valid");
    // `<=` is the comparison operator, which asserts read as boolean values.
    assert!(before <= found);
    assert!(found <= after);
}
