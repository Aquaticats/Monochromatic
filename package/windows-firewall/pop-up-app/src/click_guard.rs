//! What:
//!     The pure decision of whether an Allow or Block click is ready to count.
//! Why:
//!     A click meant for something that was under the pointer before the pop-up appeared must not answer,
//!     and a pointer placed on a button by another program must not satisfy the rest rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Arrival = 'hardware' | 'other';
//! function buttonReady(windowAge: Duration, hover: HoverState | undefined): boolean;
//! ```

/// Import `Duration` for the settle and rest thresholds.
/// What:
///     `std::time::Duration` is a span of time used by both thresholds and tests.
/// Why:
///     The guard compares measured ages without touching any Windows API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Duration } from 'node:timers';
/// ```
use std::time::Duration;

/// Import the click-source classification and device kind.
/// What:
///     `crate::input_source::ClickSource` says whether Windows called the input HARDWARE,
///     and `InputDevice` says whether it was mouse,
/// touchpad,
/// touch or pen.
/// Why:
///     Only hardware pointer movement may count toward the pointer rest rule,
///     while touch and pen skip the rest and touchpad stays like the mouse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClickSource, InputDevice } from './input_source';
/// ```
use crate::input_source::{
    ClickSource,
    InputDevice,
};

/// What:
///     `const WINDOW_SETTLE: Duration` is the second a pop-up must be on screen before its actions count.
/// Why:
///     A click meant for what was in the corner a moment ago must not answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOW_SETTLE = Duration.fromMillis(1000);
/// ```
pub const WINDOW_SETTLE: Duration = Duration::from_secs(1);

/// What:
///     `const POINTER_REST: Duration` is how long the pointer must rest on one button before a click counts.
/// Why:
///     A pointer merely passing over the button on its way somewhere else must not answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POINTER_REST = Duration.fromMillis(400);
/// ```
pub const POINTER_REST: Duration = Duration::from_millis(400);

/// What:
///     `enum Arrival` records what kind of pointer movement last brought the pointer onto a button.
/// Why:
///     A program can call `SetCursorPos` to put the pointer on Allow before a real click elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Arrival = 'hardware' | 'other';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrival {
    /// What:
    ///     `Arrival::Hardware` means Windows called the movement HARDWARE.
    /// Why:
    ///     Only hardware movement proves the person moved the pointer there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'hardware'
    /// ```
    Hardware,
    /// What:
    ///     `Arrival::Other` means the movement came from any other source.
    /// Why:
    ///     A program's `SetCursorPos` or an injected movement must not make a button ready.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'other'
    /// ```
    Other,
}

/// What:
///     `impl Arrival` maps a click-source reading to the pointer-arrival value.
/// Why:
///     The Windows pointer callback and the pure tests share one hardware-only rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Arrival { function fromSource(source: ClickSource): Arrival; }
/// ```
impl Arrival {
    /// What:
    ///     `fn from_source(source: ClickSource) -> Arrival` keeps Hardware and turns anything else into Other.
    /// Why:
    ///     The window treats only Windows' HARDWARE source as a person's pointer movement.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fromSource(source: ClickSource): Arrival
    /// ```
    pub fn from_source(source: ClickSource) -> Arrival {
        // What: Check the hardware origin on the wrapped source.
        // Why: Only Windows' HARDWARE origin may start a pointer rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (source.hardware) return 'hardware';
        // ```
        if source.hardware {
            // What: Return the hardware arrival.
            // Why: A hardware pointer movement may satisfy the arrival rule.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'hardware';
            // ```
            return Arrival::Hardware;
        }
        // What: Return the other arrival for every non-hardware source.
        // Why: Injected movement and window messages must not satisfy the rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'other';
        // ```
        return Arrival::Other;
    }
}

/// What:
///     `struct HoverState` is the measured pointer rest on one button.
/// Why:
///     The readiness check only needs the rest duration and how the pointer arrived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HoverState = { rested: Duration; arrival: Arrival };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HoverState {
    /// How long the pointer has stayed on the button.
    pub rested: Duration,
    /// What kind of movement brought the pointer onto the button.
    pub arrival: Arrival,
}

/// What:
///     `struct ButtonDecision` is the one readiness answer shared by the painted look and the click guard.
/// Why:
///     Painting and accepting a click must come from the same decision so they cannot disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ButtonDecision = { clickCounts: boolean; looksReady: boolean };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonDecision {
    /// What:
    ///     `click_counts: bool` says whether a mouse or touchpad click may answer now.
    /// Why:
    ///     The click callbacks read this field to ignore or accept the click.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // clickCounts: boolean
    /// ```
    pub click_counts: bool,
    /// What:
    ///     `looks_ready: bool` says whether the button paints at full strength.
    /// Why:
    ///     The markup reads this field so a hovered button never looks ready before a click counts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // looksReady: boolean
    /// ```
    pub looks_ready: bool,
}

/// What:
///     `fn button_decision(window_age, hover) -> ButtonDecision` makes the single look and click decision.
/// Why:
///     Every button paints and accepts clicks from this one function,
///     so the look and the click verdict cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buttonDecision(windowAge: Duration, hover: HoverState | undefined): ButtonDecision
/// ```
pub fn button_decision(
    window_age: Duration,
    hover: Option<HoverState>,
) -> ButtonDecision {
    // What: Keep both the look and the click off until the window settles.
    // Why: A click meant for what was in the corner before the pop-up must not answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (windowAge < WINDOW_SETTLE) return { clickCounts: false, looksReady: false };
    // ```
    if window_age < WINDOW_SETTLE {
        // What: Return the quiet not-ready pair for a still-settling window.
        // Why: Neither a click nor a full-strength look is allowed before the second passes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { clickCounts: false, looksReady: false };
        // ```
        return ButtonDecision {
            click_counts: false,
            looks_ready: false,
        };
    }
    // What: Read the measured hover entry or treat the pointer as elsewhere.
    // Why: A settled button not hovered by the pointer can look normal,
    //      while a hovered button must follow the pointer gate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = hover;
    // if (!state) return { clickCounts: false, looksReady: true };
    // ```
    let state = match hover {
        // What: Use the measured hover state.
        // Why: Its arrival and rest decide both the look and the click together.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(value) => value
        // ```
        Some(value) => value,
        // What: Return the settled not-hovered pair when no pointer entry exists.
        // Why: A button the pointer is not on looks normal,
        //      and a click on it cannot land without a pointer entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => return { clickCounts: false, looksReady: true }
        // ```
        None => {
            // What: Return the settled look without a clickable pointer.
            // Why: The pointer is elsewhere, so only the look applies.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { clickCounts: false, looksReady: true };
            // ```
            return ButtonDecision {
                click_counts: false,
                looks_ready: true,
            };
        }
    };
    // What: Require a hardware arrival and the full pointer rest together.
    // Why: The same true value must decide both the full-strength look and a counted click.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ready = state.arrival === 'hardware' && state.rested >= POINTER_REST;
    // ```
    let ready = state.arrival == Arrival::Hardware && state.rested >= POINTER_REST;
    // What: Return the one pair with the same value in both fields while hovered.
    // Why: A hovered button looks ready exactly when its click would count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { clickCounts: ready, looksReady: ready };
    // ```
    return ButtonDecision {
        click_counts: ready,
        looks_ready: ready,
    };
}

/// What:
///     `fn button_ready(window_age, hover) -> bool` says whether an action click may count.
/// Why:
///     The click callbacks ask the one decision for its click half.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buttonReady(windowAge: Duration, hover: HoverState | undefined): boolean
/// ```
pub fn button_ready(
    window_age: Duration,
    hover: Option<HoverState>,
) -> bool {
    // What: Return the click half of the one decision.
    // Why: Painting and clicking share that decision.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return buttonDecision(windowAge, hover).clickCounts;
    // ```
    return button_decision(window_age, hover).click_counts;
}

/// What:
///     `fn button_looks_ready(window_age, hover) -> bool` says whether a button paints at full strength.
/// Why:
///     The readiness publisher asks the same one decision for its look half.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buttonLooksReady(windowAge: Duration, hover: HoverState | undefined): boolean
/// ```
pub fn button_looks_ready(
    window_age: Duration,
    hover: Option<HoverState>,
) -> bool {
    // What: Return the look half of the one decision.
    // Why: The painted look and the click guard cannot drift apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return buttonDecision(windowAge, hover).looksReady;
    // ```
    return button_decision(window_age, hover).looks_ready;
}

/// What:
///     `struct PressState` is the recorded press-down of one action button.
/// Why:
///     A touch or pen click counts from the moment the contact comes down,
///     so its device,
///     origin and down-time must be remembered until release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PressState = { device: InputDevice; hardware: boolean; from_touch_event: boolean; down_window_age: Duration };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PressState {
    /// What:
    ///     `device: InputDevice` is the device kind the press reported.
    /// Why:
    ///     Touch and pen use the direct-contact rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // device: InputDevice
    /// ```
    pub device: InputDevice,
    /// What:
    ///     `hardware: bool` says whether the press came from Windows HARDWARE.
    /// Why:
    ///     Only hardware contact may count as a person's answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // hardware: boolean
    /// ```
    pub hardware: bool,
    /// What:
    ///     `from_touch_event: bool` says whether Slint delivered the press as a touch event.
    /// Why:
    ///     Winit reports touch and pen through Touch events,
    ///     which mark direct contact even if the device kind is unavailable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // from_touch_event: boolean
    /// ```
    pub from_touch_event: bool,
    /// What:
    ///     `down_window_age: Duration` is how long the window had been shown when the press came down.
    /// Why:
    ///     A finger or pen must come down on the button after the one-second settle,
    ///     not before.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // down_window_age: Duration
    /// ```
    pub down_window_age: Duration,
}

/// What:
///     `enum ClickVerdict` is the guard's decision for one action click.
/// Why:
///     The callbacks need to know whether to ignore the click and,
///     when answering,
///     whether the author is a person or needs permission.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClickVerdict = 'ignore' | { answer: { hardware: boolean } };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClickVerdict {
    /// What:
    ///     `ClickVerdict::Ignore` means the click must not answer at all.
    /// Why:
    ///     A click before the settle or without a proven pointer arrival must leave the window open.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'ignore'
    /// ```
    Ignore,
    /// What:
    ///     `ClickVerdict::Answer { hardware }` means the click answers with the given author origin.
    /// Why:
    ///     Hardware becomes a person's answer and any other origin needs permission.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // { answer: { hardware: boolean } }
    /// ```
    Answer {
        /// Whether the click came from hardware.
        hardware: bool,
    },
}

/// What:
///     `fn click_verdict(window_age, source, hover, press) -> ClickVerdict` applies the device rules to one action click.
/// Why:
///     Touch and pen skip pointer rest and arrival,
///     mouse and touchpad keep them,
///     and every device needs the one-second settle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clickVerdict(windowAge: Duration, source: ClickSource, hover: HoverState | undefined, press: PressState | undefined): ClickVerdict
/// ```
pub fn click_verdict(
    window_age: Duration,
    source: ClickSource,
    hover: Option<HoverState>,
    press: Option<PressState>,
) -> ClickVerdict {
    // What: Check whether this click or its recorded press is direct contact.
    // Why: Touch and pen skip the pointer rest and arrival rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const direct = source.device.isDirectContact() || press?.device.isDirectContact() || press?.from_touch_event;
    // ```
    let press_direct = match press {
        // What: Read the press's device and touch-event marker.
        // Why: Winit delivers touch and pen through Touch events.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(p) => p.device.isDirectContact() || p.from_touch_event
        // ```
        Some(value) => value.device.is_direct_contact() || value.from_touch_event,
        // What: A missing press has no direct-contact marker.
        // Why: Mouse path does not need a recorded press.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => false
        // ```
        None => false,
    };
    // What: Combine the click source and the press marker.
    // Why: Either one can identify a touch or pen contact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const direct = source.device.isDirectContact() || press_direct;
    // ```
    let direct = source.device.is_direct_contact() || press_direct;
    // What: Apply the direct-contact rule for touch and pen.
    // Why: Their contact comes down at once and has no resting pointer or arrival movement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (direct) { ... }
    // ```
    if direct {
        // What: Require the recorded press to know when the contact came down.
        // Why: A touch without a down record cannot prove it came after the second.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const p = press; if (!p) return 'ignore';
        // ```
        let recorded = match press {
            // What: Use the recorded press.
            // Why: It holds the down-time and hardware origin.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            Some(value) => value,
            // What: Ignore a direct-contact click with no down record.
            // Why: The down-time rule cannot be checked without it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // None => return 'ignore'
            // ```
            None => return ClickVerdict::Ignore,
        };
        // What: Refuse a contact that came down before the window settled.
        // Why: A finger must come down on the button after the second, not before.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (recorded.down_window_age < WINDOW_SETTLE) return 'ignore';
        // ```
        if recorded.down_window_age < WINDOW_SETTLE {
            // What: Ignore the too-early contact.
            // Why: The person must lift and touch again after the settle.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'ignore';
            // ```
            return ClickVerdict::Ignore;
        }
        // What: Refuse a click whose current window age is still under the settle.
        // Why: The second rule applies to the click moment as well.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (window_age < WINDOW_SETTLE) return 'ignore';
        // ```
        if window_age < WINDOW_SETTLE {
            // What: Ignore the click while the window is still settling.
            // Why: A click meant for what was there before must not answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'ignore';
            // ```
            return ClickVerdict::Ignore;
        }
        // What: Answer with the press origin.
        // Why: Hardware touch or pen becomes a person's answer and injected contact needs permission.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { answer: { hardware: recorded.hardware } };
        // ```
        return ClickVerdict::Answer {
            hardware: recorded.hardware,
        };
    }
    // What: Apply the mouse and touchpad pointer rule.
    // Why: Those devices move a pointer and need the settle, hardware arrival and rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!buttonReady(windowAge, hover)) return 'ignore';
    // ```
    if !button_ready(window_age, hover) {
        // What: Ignore the click when the pointer rule fails.
        // Why: The button is not ready for a pointer click.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'ignore';
        // ```
        return ClickVerdict::Ignore;
    }
    // What: Answer with the click source's `hardware` flag in the verdict.
    // Why: Callbacks turn that one flag into a person's answer or a needs-permission mark.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { answer: { hardware: source.hardware } };
    // ```
    return ClickVerdict::Answer {
        hardware: source.hardware,
    };
}

/// What:
///     `fn pointer_hover_applies(source: ClickSource) -> bool` says whether pointer activity updates hover rest.
/// Why:
///     Touch and pen contacts must not leave a resting hover or dimmed button look behind,
///     while any other source records an unready entry so look and click cannot disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pointerHoverApplies(source: ClickSource): boolean
/// ```
pub fn pointer_hover_applies(source: ClickSource) -> bool {
    // What: Accept hover updates from every device except touch and pen.
    // Why: Touch and pen are direct contact; an unknown source still needs an unready entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return source.device.movesPointer();
    // ```
    return source.device.moves_pointer();
}

/// What:
///     `fn list_choice_accepts(source: ClickSource) -> bool` says whether a choice button or list row takes this click.
/// Why:
///     Choice buttons and rows accept any hardware device and ignore injected or window-message input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listChoiceAccepts(source: ClickSource): boolean
/// ```
pub fn list_choice_accepts(source: ClickSource) -> bool {
    // What: Accept only HARDWARE origins.
    // Why: Hardware touch, pen, touchpad and mouse all count and injected input stays out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return source.hardware;
    // ```
    return source.hardware;
}

/// What:
///     `enum ActionButton` names the two action buttons that have a readiness gate.
/// Why:
///     Each button tracks its own pointer rest and publishes its own ready state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ActionButton = 'allow' | 'block';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionButton {
    /// What:
    ///     `ActionButton::Allow` is the Allow button.
    /// Why:
    ///     Its gate and ready state stay separate from Block's.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'allow'
    /// ```
    Allow,
    /// What:
    ///     `ActionButton::Block` is the Block button.
    /// Why:
    ///     Its countdown and label change independently of Allow.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'block'
    /// ```
    Block,
}

/// What:
///     `mod tests;` pulls in the sidecar test file `click_guard_tests.rs`,
///     which covers the window settle,
///     pointer rest,
///     touch and pen contact and hardware-origin rules.
/// Why:
///     The click-readiness rules must be pinned on Linux without a real window or pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './click_guard.test';
/// ```
#[cfg(test)]
#[path = "click_guard_tests.rs"]
mod tests;
