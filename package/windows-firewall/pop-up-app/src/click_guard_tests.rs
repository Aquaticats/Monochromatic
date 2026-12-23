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
    ClickVerdict,
    HoverState,
    POINTER_REST,
    PressState,
    WINDOW_SETTLE,
    button_looks_ready,
    button_ready,
    click_verdict,
    list_choice_accepts,
    pointer_hover_applies,
};

/// Import the click source and device kinds used by the guard tests.
/// What:
///     `crate::input_source` gives `ClickSource` and `InputDevice`.
/// Why:
///     Tests build mouse,
/// touchpad,
/// touch and pen sources with both origins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClickSource, InputDevice } from './input_source';
/// ```
use crate::input_source::{
    ClickSource,
    InputDevice,
};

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
        Arrival::from_source(ClickSource::hardware(InputDevice::Mouse)),
        Arrival::Hardware
    );
    assert_eq!(
        Arrival::from_source(ClickSource::not_hardware(InputDevice::Mouse)),
        Arrival::Other
    );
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

/// What:
///     `fn press` builds a recorded press for one device and down-time.
/// Why:
///     Touch,
///     pen and touchpad cases differ only in these press fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function press(device: InputDevice, hardware: boolean, fromTouch: boolean, downMs: number): PressState
/// ```
fn press(
    device: InputDevice,
    hardware: bool,
    from_touch_event: bool,
    down_milliseconds: u64,
) -> PressState {
    // What: Build the press state with the given window-age at down.
    // Why: The guard checks that age against the one-second settle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { device, hardware, from_touch_event, down_window_age: Duration.fromMillis(downMs) };
    // ```
    return PressState {
        device,
        hardware,
        from_touch_event,
        down_window_age: Duration::from_millis(down_milliseconds),
    };
}

/// What:
///     Checks that touch and pen from HARDWARE answer after the window settles without pointer rest.
/// Why:
///     A finger or pen comes down and is a click at once,
///     so a 400 ms rest would block the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('touch and pen answer without rest', () => { ... });
/// ```
#[test]
fn touch_and_pen_from_hardware_need_only_the_window_settle() {
    // What: Give a touch press after the window settled with no hover or rest.
    // Why: Direct contact must not wait for a pointer dwell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(clickVerdict(WINDOW_SETTLE, ClickSource.hardware('touch'), undefined, press('touch', true, true, 1000))).toEqual({ answer: { hardware: true } });
    // ```
    let touch = click_verdict(
        WINDOW_SETTLE,
        ClickSource::hardware(InputDevice::Touch),
        None,
        Some(press(InputDevice::Touch, true, true, 1000)),
    );
    assert_eq!(
        touch,
        ClickVerdict::Answer {
            hardware: true
        }
    );
    // What: Give a pen press after the window settled with no hover or rest.
    // Why: Pen contact also answers at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(clickVerdict(WINDOW_SETTLE, ClickSource.hardware('pen'), undefined, press('pen', true, true, 1000))).toEqual({ answer: { hardware: true } });
    // ```
    let pen = click_verdict(
        WINDOW_SETTLE,
        ClickSource::hardware(InputDevice::Pen),
        None,
        Some(press(InputDevice::Pen, true, true, 1000)),
    );
    assert_eq!(
        pen,
        ClickVerdict::Answer {
            hardware: true
        }
    );
}

/// What:
///     Checks that touch contact coming down before the second is ignored even if released later.
/// Why:
///     The finger must come down on the button after the settle,
///     not before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('touch down before settle is ignored', () => { ... });
/// ```
#[test]
fn touch_down_before_the_second_is_ignored_even_when_released_later() {
    // What: Compare a press one millisecond before the settle with one at the boundary.
    // Why: The down-time, not the release-time, decides the one-second rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(clickVerdict(WINDOW_SETTLE + 500ms, ClickSource.hardware('touch'), undefined, press('touch', true, true, 999))).toBe('ignore');
    // ```
    let early = click_verdict(
        WINDOW_SETTLE + Duration::from_millis(500),
        ClickSource::hardware(InputDevice::Touch),
        None,
        Some(press(InputDevice::Touch, true, true, 999)),
    );
    assert_eq!(early, ClickVerdict::Ignore);
    let at_boundary = click_verdict(
        WINDOW_SETTLE,
        ClickSource::hardware(InputDevice::Touch),
        None,
        Some(press(InputDevice::Touch, true, true, 1000)),
    );
    assert_eq!(
        at_boundary,
        ClickVerdict::Answer {
            hardware: true
        }
    );
}

/// What:
///     Checks that touchpad keeps the mouse pointer rest rule while touch does not.
/// Why:
///     A touchpad moves a pointer and stays as the mouse is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('touchpad stays mouse rule', () => { ... });
/// ```
#[test]
fn touchpad_keeps_the_mouse_rest_rule_unlike_touch() {
    // What: Compare touch and touchpad with the same settled press and no hover rest.
    // Why: Touch answers while touchpad still waits for the pointer rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(clickVerdict(WINDOW_SETTLE, ClickSource.hardware('touch'), undefined, press('touch', true, true, 1000))).toEqual({ answer: { hardware: true } });
    // ```
    let touch = click_verdict(
        WINDOW_SETTLE,
        ClickSource::hardware(InputDevice::Touch),
        None,
        Some(press(InputDevice::Touch, true, true, 1000)),
    );
    assert_eq!(
        touch,
        ClickVerdict::Answer {
            hardware: true
        }
    );
    let touchpad = click_verdict(
        WINDOW_SETTLE,
        ClickSource::hardware(InputDevice::Touchpad),
        None,
        Some(press(InputDevice::Touchpad, true, false, 1000)),
    );
    assert_eq!(touchpad, ClickVerdict::Ignore);
    // What: Give the touchpad a resting hardware pointer hover.
    // Why: Its click then answers like the mouse.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(clickVerdict(WINDOW_SETTLE, ClickSource.hardware('touchpad'), rested(400), press('touchpad', true, false, 1000))).toEqual({ answer: { hardware: true } });
    // ```
    let resting = click_verdict(
        WINDOW_SETTLE,
        ClickSource::hardware(InputDevice::Touchpad),
        Some(rested(400)),
        Some(press(InputDevice::Touchpad, true, false, 1000)),
    );
    assert_eq!(
        resting,
        ClickVerdict::Answer {
            hardware: true
        }
    );
}

/// What:
///     Checks that injected touch answers with needs-permission hardware false.
/// Why:
///     InjectTouchInput is INJECTED and must not count as a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('injected touch needs permission', () => { ... });
/// ```
#[test]
fn injected_touch_needs_permission() {
    // What: Give an injected touch press after the window settled.
    // Why: It must answer with hardware false so the service asks Windows for permission.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(clickVerdict(WINDOW_SETTLE, ClickSource.notHardware('touch'), undefined, press('touch', false, true, 1000))).toEqual({ answer: { hardware: false } });
    // ```
    let verdict = click_verdict(
        WINDOW_SETTLE,
        ClickSource::not_hardware(InputDevice::Touch),
        None,
        Some(press(InputDevice::Touch, false, true, 1000)),
    );
    assert_eq!(
        verdict,
        ClickVerdict::Answer {
            hardware: false
        }
    );
}

/// What:
///     Checks that touch promoted to mouse messages still counts as direct touch,
///     not injected.
/// Why:
///     Windows can turn touch into mouse messages,
///     and those hardware messages must answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('touch mouse messages count', () => { ... });
/// ```
#[test]
fn mouse_messages_made_from_touch_count_without_rest() {
    // What: Give a hardware touch source with no touch-event marker and no pointer hover.
    // Why: The device kind still says touch, so the direct-contact rule answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(clickVerdict(WINDOW_SETTLE, ClickSource.hardware('touch'), undefined, press('touch', true, false, 1000))).toEqual({ answer: { hardware: true } });
    // ```
    let promoted = click_verdict(
        WINDOW_SETTLE,
        ClickSource::hardware(InputDevice::Touch),
        None,
        Some(press(InputDevice::Touch, true, false, 1000)),
    );
    assert_eq!(
        promoted,
        ClickVerdict::Answer {
            hardware: true
        }
    );
}

/// What:
///     Checks that touch and pen movement does not create a hover rest or keep the dimmed look.
/// Why:
///     A finger that went away must leave no resting hover behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('touch does not make hover rest', () => { ... });
/// ```
#[test]
fn touch_and_pen_never_settle_a_pointer_hover_rest() {
    // What: Ask which sources update hover rest.
    // Why: Only mouse and touchpad move a pointer with hover.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(pointerHoverApplies(ClickSource.hardware('touch'))).toBe(false);
    // ```
    assert!(!pointer_hover_applies(ClickSource::hardware(
        InputDevice::Touch
    )));
    assert!(!pointer_hover_applies(ClickSource::hardware(
        InputDevice::Pen
    )));
    assert!(pointer_hover_applies(ClickSource::hardware(
        InputDevice::Mouse
    )));
    assert!(pointer_hover_applies(ClickSource::hardware(
        InputDevice::Touchpad
    )));
    // What: Check that the settled button look is ready with no hover.
    // Why: After the finger leaves, no hover was created, so the button stays undimmed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(buttonLooksReady(WINDOW_SETTLE, undefined)).toBe(true);
    // ```
    assert!(button_looks_ready(WINDOW_SETTLE, None));
}

/// What:
///     Checks that choice buttons and list rows accept hardware touch and refuse injected touch.
/// Why:
///     The two lists have to work by finger while injected input stays out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('list choices accept touch', () => { ... });
/// ```
#[test]
fn list_choices_accept_hardware_touch_and_refuse_injected_touch() {
    // What: Check both origins for touch and mouse on list choices.
    // Why: Hardware touch must work and injected touch must not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(listChoiceAccepts(ClickSource.hardware('touch'))).toBe(true);
    // ```
    assert!(list_choice_accepts(ClickSource::hardware(
        InputDevice::Touch
    )));
    assert!(list_choice_accepts(ClickSource::hardware(
        InputDevice::Mouse
    )));
    assert!(!list_choice_accepts(ClickSource::not_hardware(
        InputDevice::Touch
    )));
    assert!(!list_choice_accepts(ClickSource::not_hardware(
        InputDevice::Mouse
    )));
}
