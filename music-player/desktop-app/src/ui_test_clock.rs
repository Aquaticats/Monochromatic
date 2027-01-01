//! The test clock and the frame settling of the window tests.
//!
//! What:
//! `CLOCK_MS` is the test clock in milliseconds,
//! `settle` lets Slint run its pending `changed` handlers and timers,
//! and `advance` moves the mock clock forward in frames.
//! Why:
//! a timer fires once per update however far the clock jumped,
//! so the tests advance the clock in 16 ms frames as a window does,
//! and the hint thresholds read the same clock.

/// Imports the cell that holds the test clock in milliseconds.
use std::cell::Cell;

thread_local! {
    /// What:
    /// the test clock in milliseconds,
    /// which `advance` moves together with Slint's mock clock.
    static CLOCK_MS: Cell<u64> = const { Cell::new(10_000) };
}

/// What:
/// `clock_ms` reads the test clock in milliseconds.
/// Why:
/// a fresh window hands the hint thresholds the same clock the test advances.
pub(super) fn clock_ms() -> u64 {
    return CLOCK_MS.get();
}

/// What:
/// `settle` lets Slint run its pending `changed` handlers and timers,
/// as the event loop does before a frame.
/// Why:
/// a test reads the state a frame would show without waiting for a real frame.
pub(crate) fn settle() {
    slint::platform::update_timers_and_animations();
}

/// What:
/// `advance` moves the mock clock forward in 16 ms frames,
/// running the timers after each,
/// as a window does.
/// Why:
/// a timer fires once per update however far the clock jumped,
/// so one big jump would count as one frame.
pub(crate) fn advance(milliseconds: u64) {
    let mut remaining = milliseconds;
    while remaining > 0 {
        let step = remaining.min(16);
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(step));
        CLOCK_MS.set(CLOCK_MS.get() + step);
        crate::ui_hints::set_test_clock_ms(CLOCK_MS.get());
        settle();
        remaining -= step;
    }
}
