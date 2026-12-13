//! What:
//!  The boot clock boundaries and the complete on-disk account.
//! Why:
//!  A charge lost at the boundary lets an extra idle event run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(charge(old, boundary, cost, period).spent).toBe(cost);
//! ```

use super::{
    Duration,
    MILLISECOND,
    Window,
    charge,
    maximum_line_bytes,
};

/// One second lets the fixture check both sides without sleeping.
const PERIOD: Duration = Duration::from_secs(1);

#[test]
fn the_charge_stays_in_the_first_window_until_its_exact_end() {
    let first: Window = charge(None, MILLISECOND, MILLISECOND, PERIOD);
    let boundary: Duration = first.opened + PERIOD;
    let again: Window = charge(
        Some(first.clone()),
        boundary - MILLISECOND,
        MILLISECOND,
        PERIOD,
    );
    assert_eq!(again.opened, first.opened);
    assert_eq!(again.stamp, first.stamp);
    assert_eq!(again.spent, first.spent + MILLISECOND);
    assert!(again.open_at(boundary - MILLISECOND, PERIOD));
    assert!(!again.open_at(boundary, PERIOD));
    let fresh: Window = charge(Some(again), boundary, MILLISECOND, PERIOD);
    assert_eq!(fresh.opened, boundary);
    assert_eq!(fresh.spent, MILLISECOND);
}

#[test]
fn a_long_pass_spends_its_whole_duration_in_the_window_it_opens_at_the_end() {
    let first: Window = charge(None, MILLISECOND, MILLISECOND, PERIOD);
    let elapsed: Duration = PERIOD + MILLISECOND;
    let end: Duration = first.opened + elapsed;
    let next: Window = charge(Some(first), end, elapsed, PERIOD);
    assert_eq!(next.opened, end);
    assert_eq!(next.spent, elapsed);
    assert!(next.open_at(end, PERIOD));
}

#[test]
fn boot_seconds_round_trip_and_short_passes_cannot_escape_the_charge() {
    let tick: Duration = Duration::from_nanos(1);
    let pass: Window = charge(None, PERIOD + MILLISECOND + tick, tick, PERIOD);
    assert_eq!(pass.opened, PERIOD + MILLISECOND);
    assert_eq!(pass.spent, MILLISECOND);
    assert_eq!(
        Window::read(&pass.line(), pass.opened).as_ref(),
        Some(&pass)
    );
    let largest: Window = charge(None, Duration::MAX, Duration::MAX, PERIOD);
    assert_eq!(largest.line().len() as u64, maximum_line_bytes());
    assert_eq!(Window::read(&largest.line(), Duration::MAX), Some(largest));
}

#[test]
fn another_version_an_extra_line_a_future_start_and_partial_fields_never_hold_a_pass() {
    let first: Window = charge(None, PERIOD, MILLISECOND, PERIOD);
    let line: String = first.line();
    let seconds: String = format!("{}.000", PERIOD.as_secs());
    let amount: String = format!(" {} ", first.spent.as_millis());
    assert!(Window::read(&line, first.opened - MILLISECOND).is_none());
    for bad in [
        line.replace(super::VERSION, "v?"),
        line.replace(&seconds, "1.00"),
        line.replace(&seconds, "+1"),
        line.replace(&amount, " -1 "),
        line.replace(&first.stamp, "missing-offset"),
        line.replace(&first.stamp, &format!("{} extra", first.stamp)),
        line.trim_end().to_owned(),
        line.repeat(2),
    ] {
        assert!(Window::read(&bad, PERIOD).is_none(), "{bad:?}");
    }
}
