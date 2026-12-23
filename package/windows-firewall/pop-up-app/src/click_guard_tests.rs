//! What:
//!     Tests for the click readiness guard:
//!     the one-second settle,
//!     the pointer rest and the hardware arrival rule.
//! Why:
//!     These checks keep a click meant for another window,
//!     or a pointer placed by another program,
//!     from answering the pop-up.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('click guard', () => { ... });
//! ```

/// Import the guard values under test.
/// What:
///     `crate::click_guard` holds `Arrival`,
///     `HoverState`,
///     `POINTER_REST`,
///     `WINDOW_SETTLE` and `button_ready`.
/// Why:
///     Tests pass concrete durations into the pure readiness check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Arrival, HoverState, POINTER_REST, WINDOW_SETTLE, button_ready } from './click_guard';
/// ```
use crate::click_guard::{
    Arrival,
    HoverState,
    POINTER_REST,
    WINDOW_SETTLE,
    button_looks_ready,
    button_ready,
};

/// Import the click source used by the arrival mapping test.
/// What:
///     `crate::input_source::ClickSource` is Hardware or Other.
/// Why:
///     The guard maps a hardware source to a hardware arrival and anything else to other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClickSource } from './input_source';
/// ```
use crate::input_source::ClickSource;

/// Import `Duration` for building test thresholds.
/// What:
///     `std::time::Duration` constructs the millisecond and second values used below.
/// Why:
///     Tests compare exact boundaries of the time rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Duration } from 'node:timers';
/// ```
use std::time::Duration;

/// What:
///     `fn rested` builds a hardware-arrived hover state with the given rest.
/// Why:
///     Most readiness cases differ only in rest or window age.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rested(ms: number): HoverState
/// ```
fn rested(milliseconds: u64) -> HoverState {
    // What: Build a hardware hover state with that rest.
    // Why: The helper keeps each test focused on one boundary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { rested: Duration.fromMillis(milliseconds), arrival: 'hardware' };
    // ```
    return HoverState {
        rested: Duration::from_millis(milliseconds),
        arrival: Arrival::Hardware,
    };
}

/// What:
///     Checks that the window must be on screen for a full second.
/// Why:
///     A click aimed at what was in the corner before the pop-up must not answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('window settle boundary', () => { ... });
/// ```
#[test]
fn window_must_be_on_screen_for_one_second() {
    // What: Check one millisecond before and at the boundary with a resting pointer.
    // Why: The settle threshold must be exactly one second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(buttonReady(WINDOW_SETTLE - 1ms, rested(1000))).toBe(false);
    // expect(buttonReady(WINDOW_SETTLE, rested(1000))).toBe(true);
    // ```
    assert!(!button_ready(
        WINDOW_SETTLE - Duration::from_millis(1),
        Some(rested(1000))
    ));
    assert!(button_ready(WINDOW_SETTLE, Some(rested(1000))));
}

/// What:
///     Checks that the pointer must rest on the button and arrive by hardware movement.
/// Why:
///     Quick passing,
///     missing hover and a pointer placed by another program must fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('pointer rest and arrival', () => { ... });
/// ```
#[test]
fn button_click_needs_pointer_rest_and_hardware_arrival() {
    // What: Check the rest boundary, missing hover and non-hardware arrival.
    // Why: All three conditions are part of the same guard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(buttonReady(WINDOW_SETTLE, rested(399))).toBe(false);
    // expect(buttonReady(WINDOW_SETTLE, rested(400))).toBe(true);
    // ```
    assert!(!button_ready(WINDOW_SETTLE, Some(rested(399))));
    assert!(button_ready(WINDOW_SETTLE, Some(rested(400))));
    assert_eq!(POINTER_REST, Duration::from_millis(400));
    assert!(!button_ready(WINDOW_SETTLE, None));
    // What: Give a long rest but a non-hardware arrival.
    // Why: A program that sets the pointer there must never make the button ready.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(buttonReady(WINDOW_SETTLE, { rested: 1000ms, arrival: 'other' })).toBe(false);
    // ```
    assert!(!button_ready(
        WINDOW_SETTLE,
        Some(HoverState {
            rested: Duration::from_millis(1000),
            arrival: Arrival::Other,
        })
    ));
}

/// What:
///     Checks the source-to-arrival mapping used by the Windows pointer callback.
/// Why:
///     Only Windows' HARDWARE source may mark pointer arrival as hardware.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('arrival from click source', () => { ... });
/// ```
#[test]
fn pointer_arrival_source_is_hardware_only() {
    // What: Map both click sources into arrival values.
    // Why: The mapping is the narrow gate for the pointer rest rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(Arrival.fromSource('hardware')).toBe('hardware');
    // ```
    assert_eq!(
        Arrival::from_source(ClickSource::Hardware),
        Arrival::Hardware
    );
    assert_eq!(Arrival::from_source(ClickSource::Other), Arrival::Other);
}

/// What:
///     Checks the quiet ready look while settling and while hovered before ready.
/// Why:
///     The buttons should look normal after settling,
///     yet stay dim while a pointer wait is unfinished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('ready look', () => { ... });
/// ```
#[test]
fn buttons_look_dim_until_settled_and_while_hover_waits() {
    // What: Check the look before settling, after settling with no hover, and while hovered.
    // Why: The quiet cue appears at exactly the moments a click would not count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(buttonLooksReady(900ms, undefined)).toBe(false);
    // ```
    assert!(!button_looks_ready(Duration::from_millis(900), None));
    assert!(button_looks_ready(WINDOW_SETTLE, None));
    assert!(!button_looks_ready(WINDOW_SETTLE, Some(rested(100))));
    assert!(button_looks_ready(WINDOW_SETTLE, Some(rested(400))));
    assert!(!button_looks_ready(
        WINDOW_SETTLE,
        Some(HoverState {
            rested: Duration::from_millis(1000),
            arrival: Arrival::Other,
        })
    ));
}
