//! What:
//!     Tests for one action button's pointer rest and for the shared look and click decision.
//! Why:
//!     A pointer already on a button at window open,
//!     moving away and back,
//!     fast passes,
//!     a list over the button,
//!     touch and pen,
//!     and a program moving the pointer must each agree with the README.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('pointer rest', () => { ... });
//! ```

/// Import the pointer-rest functions under test.
/// What:
///     `crate::pointer_rest` holds `PointerEntry`,
/// `pointer_rest_after_press`,
/// `reconcile_pointer` and `record_pointer_activity` from this crate.
/// Why:
///     Tests drive pointer entry and leaving through the same pure functions as the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PointerEntry, pointerRestAfterPress, reconcilePointer, recordPointerActivity } from './pointer_rest';
/// ```
use crate::pointer_rest::{
    PointerEntry,
    pointer_position_changed,
    pointer_rest_after_press,
    reconcile_pointer,
    record_pointer_activity,
};

/// Import the click guard decisions compared by the tests.
/// What:
///     `crate::click_guard` holds `ActionButton`,
/// `Arrival`,
/// `ClickVerdict`,
/// `HoverState`,
/// `PressState`,
/// `WINDOW_SETTLE`,
/// `button_decision`,
/// `button_looks_ready`,
/// `button_ready` and `click_verdict`.
/// Why:
///     Each test checks both the click verdict and the painted readiness from one state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Arrival, ClickVerdict, HoverState, PressState, WINDOW_SETTLE, buttonDecision, buttonLooksReady, buttonReady, clickVerdict } from './click_guard';
/// ```
use crate::click_guard::{
    Arrival,
    ClickVerdict,
    HoverState,
    PressState,
    WINDOW_SETTLE,
    button_decision,
    button_looks_ready,
    button_ready,
    click_verdict,
};

/// Import the click sources and devices used in pointer events.
/// What:
///     `crate::input_source` gives `ClickSource` and `InputDevice`.
/// Why:
///     The tests name mouse,
///     touchpad,
///     touch,
///     pen and unknown sources explicitly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClickSource, InputDevice } from './input_source';
/// ```
use crate::input_source::{
    ClickSource,
    InputDevice,
};

/// Import the countdown state that answers a person who never moves.
/// What:
///     `crate::prompt_state` gives `COUNTDOWN_SECONDS` and `PromptState`.
/// Why:
///     A dim button must not leave the window open forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COUNTDOWN_SECONDS, PromptState } from './prompt_state';
/// ```
use crate::prompt_state::{
    COUNTDOWN_SECONDS,
    PromptState,
};

/// Import the question fixture used for the countdown check.
/// What:
///     `crate::question` holds `Connection`,
/// `Protocol` and `Question`.
/// Why:
///     The countdown test needs one realistic question to tick.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Connection, Protocol, Question } from './question';
/// ```
use crate::question::{
    Connection,
    Protocol,
    Question,
};

/// Import the answer types checked at the end of the countdown.
/// What:
///     `crate::answer` holds `AnsweredBy`,
/// `Decision`,
/// `DurationOption` and `Scope`.
/// Why:
///     The test checks that the countdown still answers Block by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnsweredBy, Decision, DurationOption, Scope } from './answer';
/// ```
use crate::answer::{
    AnsweredBy,
    Decision,
    DurationOption,
    Scope,
};

/// Import `Duration` for building test window ages and rest spans.
/// What:
///     `std::time::Duration` is a span of time in milliseconds or seconds.
/// Why:
///     Boundary tests compare exact settle and rest values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Duration } from 'node:timers';
/// ```
use std::time::Duration;

/// Import `Instant` for the pointer-start moments.
/// What:
///     `std::time::Instant` marks when a pointer entry started.
/// Why:
///     Readiness subtracts that start from the decision moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Instant } from 'node:timers';
/// ```
use std::time::Instant;

/// What:
///     `fn mouse_hardware` builds a HARDWARE mouse source.
/// Why:
///     The tests use a real hand's pointer movement as the ready-making arrival.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mouseHardware(): ClickSource
/// ```
fn mouse_hardware() -> ClickSource {
    // What: Pair the mouse device with the hardware origin.
    // Why: A hand moving the mouse is the only pointer movement that may make a button ready.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ClickSource.hardware('mouse');
    // ```
    return ClickSource::hardware(InputDevice::Mouse);
}

/// What:
///     `fn mouse_other` builds a mouse source that Windows did not call HARDWARE.
/// Why:
///     A program's pointer move or window message must leave the button unready.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mouseOther(): ClickSource
/// ```
fn mouse_other() -> ClickSource {
    // What: Pair the mouse device with the non-hardware origin.
    // Why: A synthetic mouse message must not prove that a person moved the pointer there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ClickSource.notHardware('mouse');
    // ```
    return ClickSource::not_hardware(InputDevice::Mouse);
}

/// What:
///     `fn unknown_source` builds the source Windows reports when the message has no source.
/// Why:
///     The `changed has-hover` callback can call without a current input message,
///     and that source must still record or clear the hover entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unknownSource(): ClickSource
/// ```
fn unknown_source() -> ClickSource {
    // What: Pair an unknown device with a non-hardware origin.
    // Why: An unavailable input source proves nothing about a hand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ClickSource.notHardware('other');
    // ```
    return ClickSource::not_hardware(InputDevice::Other);
}

/// What:
///     `fn hover_at` turns a stored pointer entry into the guard's measured hover state.
/// Why:
///     Both the look and the click verdict take the same measured hover value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hoverAt(entry: PointerEntry | undefined, now: Instant): HoverState | undefined
/// ```
fn hover_at(
    entry: Option<PointerEntry>,
    now: Instant,
) -> Option<HoverState> {
    // What: Map a present entry to its rested duration and arrival kind.
    // Why: The guard compares those two values with the threshold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return entry ? { rested: now.minus(entry.started), arrival: entry.arrival } : undefined;
    // ```
    return entry.map(|value| return value.hover_state(now));
}

/// What:
///     `fn mouse_click_on_hover` asks the guard about a HARDWARE mouse click at one state.
/// Why:
///     Every pointer scenario ends by checking whether a real click counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mouseClickOnHover(windowAge: Duration, hover: HoverState | undefined): ClickVerdict
/// ```
fn mouse_click_on_hover(
    window_age: Duration,
    hover: Option<HoverState>,
) -> ClickVerdict {
    // What: Ask the guard with a hardware mouse click and no recorded press.
    // Why: Mouse and touchpad clicks use the hover rest rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return clickVerdict(windowAge, ClickSource.hardware('mouse'), hover, undefined);
    // ```
    return click_verdict(window_age, mouse_hardware(), hover, None);
}

/// What:
///     `fn answer_question` builds one realistic outgoing question for the countdown check.
/// Why:
///     The countdown state needs a parsed question shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerQuestion(): Question
/// ```
fn answer_question() -> Question {
    // What: Return a fixed TCP question.
    // Why: The countdown test only cares that a question exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name: 'cargo.exe', path: 'C:\\cargo.exe', signer: 'Rust', connection: { protocol: 'tcp', port: 443, address: 'example.test' } };
    // ```
    return Question {
        name: "cargo.exe".to_string(),
        path: "C:\\cargo.exe".to_string(),
        signer: Some("Rust".to_string()),
        connection: Connection {
            protocol: Protocol::Tcp,
            port: 443,
            address: "example.test".to_string(),
        },
    };
}

/// What:
///     Checks that a pointer already on Allow when the window opens stays dim and ignored until moved,
///     and that a small hardware move makes it ready after settle and rest.
/// Why:
///     This is the reported fault:
///     a button looked ready and ignored the click.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('pointer already at open waits for a move', () => { ... });
/// ```
#[test]
fn pointer_already_on_button_when_window_opens_waits_for_a_move() {
    // What: Read one base moment for the pointer already resting on Allow when the window opens.
    // Why: All durations are relative to this moment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = Instant.now();
    // ```
    let base = Instant::now();
    // What: Record the pointer already present on Allow at window open.
    // Why: The initial presence is unproven, so its arrival is not hardware.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const present = reconcilePointer(undefined, true, base);
    // ```
    let present = reconcile_pointer(None, true, base);
    // What: Check that the entry exists and carries the unproven arrival.
    // Why: A missing entry would let the button look ready while a click is ignored.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(present?.arrival).toBe('other');
    // ```
    assert_eq!(
        present.map(|value| return value.arrival),
        Some(Arrival::Other)
    );
    // What: Measure the state after the one-second window settle without any movement.
    // Why: The button must still look dim and ignore the click.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const settled = hoverAt(present, base + 1000ms);
    // ```
    let settled = hover_at(present, base + Duration::from_secs(1));
    assert!(!button_looks_ready(WINDOW_SETTLE, settled));
    assert!(!button_ready(WINDOW_SETTLE, settled));
    assert_eq!(
        mouse_click_on_hover(WINDOW_SETTLE, settled),
        ClickVerdict::Ignore
    );
    // What: Move the pointer a little on Allow after the settle.
    // Why: That hardware movement starts a fresh rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const movedAt = base + 1000ms;
    // const moved = recordPointerActivity(present, true, true, ClickSource.hardware('mouse'), movedAt);
    // ```
    let moved_at = base + Duration::from_secs(1);
    let moved = record_pointer_activity(present, true, true, mouse_hardware(), moved_at);
    assert_eq!(
        moved.map(|value| return value.arrival),
        Some(Arrival::Hardware)
    );
    // What: Check the click at 399 ms of rest.
    // Why: The rest threshold is 400 ms, so one millisecond early must fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const almost = hoverAt(moved, movedAt + 399ms);
    // ```
    let almost = hover_at(moved, moved_at + Duration::from_millis(399));
    assert!(!button_looks_ready(Duration::from_millis(1399), almost));
    assert!(!button_ready(Duration::from_millis(1399), almost));
    assert_eq!(
        mouse_click_on_hover(Duration::from_millis(1399), almost),
        ClickVerdict::Ignore
    );
    // What: Check the click at 400 ms of rest.
    // Why: The button now looks ready and the click must count as the person's answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ready = hoverAt(moved, movedAt + 400ms);
    // ```
    let ready = hover_at(moved, moved_at + Duration::from_millis(400));
    assert!(button_looks_ready(Duration::from_millis(1400), ready));
    assert!(button_ready(Duration::from_millis(1400), ready));
    assert_eq!(
        mouse_click_on_hover(Duration::from_millis(1400), ready),
        ClickVerdict::Answer {
            hardware: true
        }
    );
    // What: Move the pointer during the first second instead of after it.
    // Why: The window settle still holds back the click until one second on screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const earlyMove = recordPointerActivity(present, true, true, ClickSource.hardware('mouse'), base + 100ms);
    // ```
    let early_move = record_pointer_activity(
        present,
        true,
        true,
        mouse_hardware(),
        base + Duration::from_millis(100),
    );
    let early_rest = hover_at(early_move, base + Duration::from_millis(500));
    assert!(!button_looks_ready(Duration::from_millis(500), early_rest));
    assert!(!button_ready(Duration::from_millis(500), early_rest));
    let at_settle = hover_at(early_move, base + Duration::from_secs(1));
    assert!(button_looks_ready(WINDOW_SETTLE, at_settle));
    assert!(button_ready(WINDOW_SETTLE, at_settle));
    assert_eq!(
        mouse_click_on_hover(WINDOW_SETTLE, at_settle),
        ClickVerdict::Answer {
            hardware: true
        }
    );
}

/// What:
///     Checks that a person who never moves the pointer still gets the countdown's Block answer.
/// Why:
///     The button stays dim under an unmoved pointer,
///     but the window must not remain open forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('never moving is answered by the countdown', () => { ... });
/// ```
#[test]
fn pointer_never_moved_is_answered_by_the_countdown() {
    // What: Read one base moment for the pointer that never moves before the countdown ends.
    // Why: The pointer rest and countdown start together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = Instant.now();
    // ```
    let base = Instant::now();
    // What: Record the pointer present at window open and measure it at thirty seconds.
    // Why: The button must stay dim and ignored for the whole countdown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const present = reconcilePointer(undefined, true, base);
    // const late = hoverAt(present, base + 30s);
    // ```
    let present = reconcile_pointer(None, true, base);
    let late = hover_at(present, base + Duration::from_secs(30));
    assert!(!button_looks_ready(Duration::from_secs(30), late));
    assert!(!button_ready(Duration::from_secs(30), late));
    assert_eq!(
        mouse_click_on_hover(Duration::from_secs(30), late),
        ClickVerdict::Ignore
    );
    // What: Tick a prompt state through its full countdown.
    // Why: The window still resolves itself as Block without pointer movement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let state = new PromptState(answerQuestion());
    // for (let i = 0; i < 30; i++) state.tick();
    // ```
    let mut state = PromptState::new(answer_question());
    let mut last = None;
    for _ in 0..COUNTDOWN_SECONDS {
        last = state.tick();
    }
    let answer = last.expect("the last countdown tick answers");
    assert_eq!(answer.decision, Decision::Block);
    assert_eq!(answer.duration, DurationOption::UntilRestart);
    assert_eq!(answer.scope, Scope::Program);
    assert_eq!(answer.answered_by, AnsweredBy::Countdown);
}

/// What:
///     Checks that leaving clears the rest and coming back starts a new one,
///     even when the hover change reports no mouse source.
/// Why:
///     This is the moving-away-and-back case that painted ready and ignored clicks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('moving away and back restarts the rest', () => { ... });
/// ```
#[test]
fn moving_away_and_back_restarts_the_pointer_rest() {
    // What: Read one base moment for the pointer that leaves Allow and returns.
    // Why: The rest spans are measured from this moment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = Instant.now();
    // ```
    let base = Instant::now();
    // What: Build a ready hardware rest first.
    // Why: The scenario starts from a button a click would count on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readyEntry = recordPointerActivity(undefined, true, true, ClickSource.hardware('mouse'), base);
    // ```
    let ready_entry = record_pointer_activity(None, true, true, mouse_hardware(), base);
    let ready_hover = hover_at(ready_entry, base + Duration::from_millis(400));
    assert!(button_ready(WINDOW_SETTLE, ready_hover));
    // What: Leave with the source Windows reports when no input message is current.
    // Why: A missing source must still clear the entry rather than leave a stale rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const left = recordPointerActivity(readyEntry, false, false, ClickSource.notHardware('other'), base + 500ms);
    // ```
    let left = record_pointer_activity(
        ready_entry,
        false,
        false,
        unknown_source(),
        base + Duration::from_millis(500),
    );
    assert_eq!(left, None);
    // What: Enter again without a hardware movement from a hover change.
    // Why: Entering by a hover change alone proves no arrival.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const returned = recordPointerActivity(left, true, false, ClickSource.notHardware('other'), base + 700ms);
    // ```
    let returned = record_pointer_activity(
        left,
        true,
        false,
        unknown_source(),
        base + Duration::from_millis(700),
    );
    assert_eq!(
        returned.map(|value| return value.arrival),
        Some(Arrival::Other)
    );
    let returned_hover = hover_at(returned, base + Duration::from_millis(2000));
    assert!(!button_looks_ready(Duration::from_secs(2), returned_hover));
    assert_eq!(
        mouse_click_on_hover(Duration::from_secs(2), returned_hover),
        ClickVerdict::Ignore
    );
    // What: Move on the button after coming back.
    // Why: The hardware move starts the 400 ms rest over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const movedAt = base + 2000ms;
    // const moved = recordPointerActivity(returned, true, true, ClickSource.hardware('mouse'), movedAt);
    // ```
    let moved_at = base + Duration::from_millis(2000);
    let moved = record_pointer_activity(returned, true, true, mouse_hardware(), moved_at);
    let early = hover_at(moved, moved_at + Duration::from_millis(399));
    assert!(!button_ready(Duration::from_secs(2), early));
    let at_rest = hover_at(moved, moved_at + Duration::from_millis(400));
    assert!(button_looks_ready(Duration::from_millis(2400), at_rest));
    assert!(button_ready(Duration::from_millis(2400), at_rest));
    assert_eq!(
        mouse_click_on_hover(Duration::from_millis(2400), at_rest),
        ClickVerdict::Answer {
            hardware: true
        }
    );
}

/// What:
///     Checks that a fast pass over both buttons leaves neither ready until one rests.
/// Why:
///     A pointer crossing both buttons must not answer by accident.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('moving quickly over both buttons', () => { ... });
/// ```
#[test]
fn moving_quickly_over_both_buttons_leaves_neither_ready() {
    // What: Read one base moment for the quick moves over Allow and Block.
    // Why: Each quick move happens ten milliseconds after the last.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = Instant.now();
    // ```
    let base = Instant::now();
    // What: Enter Allow with a hover change, move on it, then leave it.
    // Why: The leave must clear Allow before the pointer crosses to Block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let allow = recordPointerActivity(undefined, true, false, unknown, base);
    // allow = recordPointerActivity(allow, true, true, hardwareMouse, base);
    // allow = recordPointerActivity(allow, false, false, unknown, base + 100ms);
    // ```
    let mut allow = record_pointer_activity(None, true, false, unknown_source(), base);
    allow = record_pointer_activity(allow, true, true, mouse_hardware(), base);
    allow = record_pointer_activity(
        allow,
        false,
        false,
        unknown_source(),
        base + Duration::from_millis(100),
    );
    // What: Enter and move on Block, then leave it again.
    // Why: Neither button may keep a rest from the quick pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let block = recordPointerActivity(undefined, true, false, unknown, base + 100ms);
    // block = recordPointerActivity(block, true, true, hardwareMouse, base + 100ms);
    // block = recordPointerActivity(block, false, false, unknown, base + 200ms);
    // ```
    let mut block = record_pointer_activity(
        None,
        true,
        false,
        unknown_source(),
        base + Duration::from_millis(100),
    );
    block = record_pointer_activity(
        block,
        true,
        true,
        mouse_hardware(),
        base + Duration::from_millis(100),
    );
    block = record_pointer_activity(
        block,
        false,
        false,
        unknown_source(),
        base + Duration::from_millis(200),
    );
    assert_eq!(allow, None);
    assert_eq!(block, None);
    // What: Move quickly back onto Allow and check before the rest is complete.
    // Why: The old Allow rest must not survive the trip away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // allow = recordPointerActivity(undefined, true, false, unknown, base + 200ms);
    // allow = recordPointerActivity(allow, true, true, hardwareMouse, base + 200ms);
    // ```
    allow = record_pointer_activity(
        None,
        true,
        false,
        unknown_source(),
        base + Duration::from_millis(200),
    );
    allow = record_pointer_activity(
        allow,
        true,
        true,
        mouse_hardware(),
        base + Duration::from_millis(200),
    );
    let short = hover_at(allow, base + Duration::from_millis(599));
    assert!(!button_looks_ready(Duration::from_millis(1400), short));
    assert_eq!(
        mouse_click_on_hover(Duration::from_millis(1400), short),
        ClickVerdict::Ignore
    );
    let rested = hover_at(allow, base + Duration::from_millis(600));
    assert!(button_looks_ready(Duration::from_millis(1400), rested));
    assert!(button_ready(Duration::from_millis(1400), rested));
}

/// What:
///     Checks that a list over the button clears the rest and that the button under the pointer after the list closes waits for a move.
/// Why:
///     A click on a list row is not a movement to the action button beneath it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('list over the button', () => { ... });
/// ```
#[test]
fn list_over_button_clears_rest_and_return_needs_a_new_move() {
    // What: Read one base moment for the open list covering Allow and the pointer returning.
    // Why: The rest and list times are measured from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = Instant.now();
    // ```
    let base = Instant::now();
    // What: Make Allow ready first.
    // Why: The list opens while Allow still holds a hardware rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readyEntry = recordPointerActivity(undefined, true, true, hardwareMouse, base);
    // ```
    let ready_entry = record_pointer_activity(None, true, true, mouse_hardware(), base);
    assert!(button_ready(
        WINDOW_SETTLE,
        hover_at(ready_entry, base + Duration::from_millis(400))
    ));
    // What: Count the pointer as not over the button while the list covers it.
    // Why: The list window is on top and the action button cannot be clicked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const covered = reconcilePointer(readyEntry, false, base + 500ms);
    // ```
    let covered = reconcile_pointer(ready_entry, false, base + Duration::from_millis(500));
    assert_eq!(covered, None);
    // What: Let the list close while the pointer stays over Allow.
    // Why: Presence with no hardware move must start an unproven entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const revealed = reconcilePointer(covered, true, base + 700ms);
    // ```
    let revealed = reconcile_pointer(covered, true, base + Duration::from_millis(700));
    assert_eq!(
        revealed.map(|value| return value.arrival),
        Some(Arrival::Other)
    );
    let revealed_hover = hover_at(revealed, base + Duration::from_millis(2000));
    assert!(!button_looks_ready(Duration::from_secs(2), revealed_hover));
    assert_eq!(
        mouse_click_on_hover(Duration::from_secs(2), revealed_hover),
        ClickVerdict::Ignore
    );
    // What: Move on Allow after the list closed.
    // Why: Only a new hardware move starts the rest that allows the click.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const moved = recordPointerActivity(revealed, true, true, hardwareMouse, base + 2000ms);
    // ```
    let moved = record_pointer_activity(
        revealed,
        true,
        true,
        mouse_hardware(),
        base + Duration::from_millis(2000),
    );
    let early = hover_at(moved, base + Duration::from_millis(2399));
    assert!(!button_ready(Duration::from_millis(2399), early));
    let ready = hover_at(moved, base + Duration::from_millis(2400));
    assert!(button_looks_ready(Duration::from_millis(2400), ready));
    assert!(button_ready(Duration::from_millis(2400), ready));
}

/// What:
///     Checks that touch and pen contacts never create a pointer rest,
///     clear a mouse rest on press,
///     and answer directly after the window settle.
/// Why:
///     The README promises direct contact without the mouse rest rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('touch and pen', () => { ... });
/// ```
#[test]
fn touch_and_pen_leave_no_pointer_rest_and_answer_directly() {
    // What: Read one base moment for the touch and pen presses.
    // Why: Press times are measured from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = Instant.now();
    // ```
    let base = Instant::now();
    // What: Build hardware touch and pen sources.
    // Why: Direct contact is allowed only from hardware.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const touch = ClickSource.hardware('touch');
    // const pen = ClickSource.hardware('pen');
    // ```
    let touch = ClickSource::hardware(InputDevice::Touch);
    let pen = ClickSource::hardware(InputDevice::Pen);
    // What: Send hover changes and moves for touch and pen.
    // Why: Neither may create a hover rest that would dim the button.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(recordPointerActivity(undefined, true, false, touch, base)).toBeUndefined();
    // ```
    assert_eq!(
        record_pointer_activity(None, true, false, touch, base),
        None
    );
    assert_eq!(record_pointer_activity(None, true, true, touch, base), None);
    assert_eq!(record_pointer_activity(None, true, false, pen, base), None);
    // What: Give Allow a hardware mouse rest, then press it with touch and pen.
    // Why: A direct contact clears the mouse hover rest so the button stays settled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mouseRest = recordPointerActivity(undefined, true, true, hardwareMouse, base);
    // expect(pointerRestAfterPress(mouseRest, touch, true)).toBeUndefined();
    // ```
    let mouse_rest = record_pointer_activity(None, true, true, mouse_hardware(), base);
    assert_eq!(pointer_rest_after_press(mouse_rest, touch, true), None);
    assert_eq!(pointer_rest_after_press(mouse_rest, pen, false), None);
    assert_eq!(
        pointer_rest_after_press(mouse_rest, mouse_hardware(), false),
        mouse_rest
    );
    // What: Check touch and pen presses after the settle with no hover.
    // Why: Direct contact counts without the 400 ms rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const press = { device: 'touch', hardware: true, from_touch_event: true, down_window_age: WINDOW_SETTLE };
    // expect(clickVerdict(WINDOW_SETTLE, touch, undefined, press)).toEqual({ answer: { hardware: true } });
    // ```
    let touch_press = PressState {
        device: InputDevice::Touch,
        hardware: true,
        from_touch_event: true,
        down_window_age: WINDOW_SETTLE,
    };
    assert_eq!(
        click_verdict(WINDOW_SETTLE, touch, None, Some(touch_press)),
        ClickVerdict::Answer {
            hardware: true
        }
    );
    let pen_press = PressState {
        device: InputDevice::Pen,
        hardware: true,
        from_touch_event: false,
        down_window_age: WINDOW_SETTLE,
    };
    assert_eq!(
        click_verdict(WINDOW_SETTLE, pen, None, Some(pen_press)),
        ClickVerdict::Answer {
            hardware: true
        }
    );
    // What: Check the settled button look with no hover entry after contact.
    // Why: The finger leaves no rest, so the button does not stay dimmed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(buttonLooksReady(WINDOW_SETTLE, undefined)).toBe(true);
    // ```
    assert!(button_looks_ready(WINDOW_SETTLE, None));
}

/// What:
///     Checks that a pointer moved by a program does not make a button ready,
///     and that a later real hardware move still does.
/// Why:
///     `SetCursorPos` and synthetic moves must not prove a person's arrival.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('program moved pointer', () => { ... });
/// ```
#[test]
fn pointer_moved_by_a_program_does_not_make_button_ready() {
    // What: Read one base moment for the program-moved pointer.
    // Why: Times are relative to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = Instant.now();
    // ```
    let base = Instant::now();
    // What: Put the pointer on the button with no hardware arrival.
    // Why: The presence may come from a program's pointer placement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const placed = reconcilePointer(undefined, true, base);
    // ```
    let placed = reconcile_pointer(None, true, base);
    let placed_hover = hover_at(placed, base + Duration::from_secs(1));
    assert!(!button_looks_ready(WINDOW_SETTLE, placed_hover));
    assert_eq!(
        mouse_click_on_hover(WINDOW_SETTLE, placed_hover),
        ClickVerdict::Ignore
    );
    // What: Send a non-hardware mouse movement onto the button.
    // Why: A synthetic move must remain unproven.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const synthetic = recordPointerActivity(undefined, true, true, ClickSource.notHardware('mouse'), base);
    // ```
    let synthetic = record_pointer_activity(None, true, true, mouse_other(), base);
    assert_eq!(
        synthetic.map(|value| return value.arrival),
        Some(Arrival::Other)
    );
    let synthetic_hover = hover_at(synthetic, base + Duration::from_secs(1));
    assert!(!button_ready(WINDOW_SETTLE, synthetic_hover));
    // What: Send a synthetic move while a real hardware rest already exists.
    // Why: A posted message must not erase the person's arrival while the pointer stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const realRest = recordPointerActivity(undefined, true, true, ClickSource.hardware('mouse'), base);
    // const afterSynthetic = recordPointerActivity(realRest, true, true, ClickSource.notHardware('mouse'), base + 100ms);
    // ```
    let real_rest = record_pointer_activity(None, true, true, mouse_hardware(), base);
    let after_synthetic = record_pointer_activity(
        real_rest,
        true,
        true,
        mouse_other(),
        base + Duration::from_millis(100),
    );
    assert_eq!(after_synthetic, real_rest);
    // What: Now move with a hardware mouse.
    // Why: The person's movement is allowed to make the button ready after the rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const moved = recordPointerActivity(afterSynthetic, true, true, ClickSource.hardware('mouse'), base + 1000ms);
    // ```
    let moved = record_pointer_activity(
        after_synthetic,
        true,
        true,
        mouse_hardware(),
        base + Duration::from_millis(1000),
    );
    let ready = hover_at(moved, base + Duration::from_millis(1400));
    assert!(button_ready(Duration::from_millis(1400), ready));
}

/// What:
///     Checks that a click release with no pointer movement keeps the button dim and ignored,
///     and that a small position change on the button starts the hardware rest.
/// Why:
///     Slint sends a synthetic move after a click release;
///     the promise requires a real pointer movement before a click counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('click without movement stays dim', () => { ... });
/// ```
#[test]
fn click_without_pointer_movement_does_not_make_button_ready() {
    // What: Read one base moment for the click without pointer movement.
    // Why: Rest and window ages are measured from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = Instant.now();
    // ```
    let base = Instant::now();
    // What: Record the pointer present when the window opens at a known position.
    // Why: The arrival is unproven and the position is the one the click keeps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startPosition = { x: 648, y: 667 };
    // const present = reconcilePointer(undefined, true, base);
    // ```
    let start_position = (648, 667);
    let present = reconcile_pointer(None, true, base);
    // What: Model the synthetic move after a click release at the same position.
    // Why: It must not count as a hardware movement onto the button.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const changed = pointerPositionChanged(startPosition, startPosition);
    // const afterClick = recordPointerActivity(present, true, changed, ClickSource.hardware('mouse'), base + 700ms);
    // ```
    let changed = pointer_position_changed(Some(start_position), start_position);
    assert!(!changed);
    let after_click = record_pointer_activity(
        present,
        true,
        changed,
        mouse_hardware(),
        base + Duration::from_millis(700),
    );
    // What: Check the button a second later.
    // Why: It must still look dim and ignore a click without any pointer movement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const settled = hoverAt(afterClick, base + 2000ms);
    // ```
    let settled = hover_at(after_click, base + Duration::from_millis(2000));
    assert!(!button_looks_ready(Duration::from_millis(2000), settled));
    assert!(!button_ready(Duration::from_millis(2000), settled));
    assert_eq!(
        mouse_click_on_hover(Duration::from_millis(2000), settled),
        ClickVerdict::Ignore
    );
    // What: Move the pointer a little on the same button and check the changed position.
    // Why: A real change makes the hardware movement count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const movedPosition = { x: 660, y: 667 };
    // const moved = pointerPositionChanged(startPosition, movedPosition);
    // ```
    let moved_position = (660, 667);
    let moved = pointer_position_changed(Some(start_position), moved_position);
    assert!(moved);
    let moved_at = base + Duration::from_millis(2000);
    let entry = record_pointer_activity(after_click, true, moved, mouse_hardware(), moved_at);
    let almost = hover_at(entry, moved_at + Duration::from_millis(399));
    assert!(!button_looks_ready(Duration::from_millis(2399), almost));
    let ready = hover_at(entry, moved_at + Duration::from_millis(400));
    assert!(button_looks_ready(Duration::from_millis(2400), ready));
    assert_eq!(
        mouse_click_on_hover(Duration::from_millis(2400), ready),
        ClickVerdict::Answer {
            hardware: true
        }
    );
}

/// What:
///     Checks that the painted look and the click check always come from the same decision.
/// Why:
///     The reported fault was a button that looked ready while its click was ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('look and click share one decision', () => { ... });
/// ```
#[test]
fn look_and_click_come_from_one_decision() {
    // What: List the window ages around the settle boundary.
    // Why: Both decisions must agree before and after the second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ages = [0ms, 999ms, 1000ms, 2000ms];
    // ```
    let ages = [
        Duration::from_millis(0),
        Duration::from_millis(999),
        WINDOW_SETTLE,
        Duration::from_millis(2000),
    ];
    // What: List hover cases with and without an entry.
    // Why: Missing, unproven and resting states must map to one pair of answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hovers = [undefined, ...];
    // ```
    let hovers = [
        None,
        Some(HoverState {
            rested: Duration::from_millis(0),
            arrival: Arrival::Hardware,
        }),
        Some(HoverState {
            rested: Duration::from_millis(399),
            arrival: Arrival::Hardware,
        }),
        Some(HoverState {
            rested: Duration::from_millis(400),
            arrival: Arrival::Hardware,
        }),
        Some(HoverState {
            rested: Duration::from_millis(1000),
            arrival: Arrival::Other,
        }),
    ];
    // What: Compare the wrappers and the single decision for every combination.
    // Why: A difference between the painted look and the click would fail here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const age of ages) for (const hover of hovers) {
    //   const d = buttonDecision(age, hover);
    //   expect(d.clickCounts).toBe(buttonReady(age, hover));
    //   expect(d.looksReady).toBe(buttonLooksReady(age, hover));
    //   if (hover) expect(d.looksReady).toBe(d.clickCounts);
    // }
    // ```
    for age in ages {
        for hover in hovers {
            let decision = button_decision(age, hover);
            assert_eq!(decision.click_counts, button_ready(age, hover));
            assert_eq!(decision.looks_ready, button_looks_ready(age, hover));
            if hover.is_some() {
                assert_eq!(decision.looks_ready, decision.click_counts);
            }
            if age < WINDOW_SETTLE {
                assert!(!decision.click_counts);
                assert!(!decision.looks_ready);
            }
        }
    }
}
